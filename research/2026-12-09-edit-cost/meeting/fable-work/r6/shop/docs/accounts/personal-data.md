---
type: Feature
title: Personal data
description: How the Nordlys Home shop answers requests for access to, correction and erasure of personal data, erases inactive accounts and deletes retained records when their period ends.
sources:
  - id: gdpr
    resource: https://eur-lex.europa.eu/eli/reg/2016/679/oj
    title: Regulation (EU) 2016/679, General Data Protection Regulation
  - id: bgb195
    resource: https://www.gesetze-im-internet.de/bgb/__195.html
    title: Bürgerliches Gesetzbuch (BGB) § 195, Regelmäßige Verjährungsfrist
status: draft
---

# Purpose

This feature covers what the shop does with a [personal data request](accounts.md#term:personal%20data%20request) for access, portability, correction or [erasure](accounts.md#term:erasure), how it
erases an [inactive account](accounts.md#term:inactive%20account), and how it deletes [retained records](accounts.md#term:retained%20record) when their period ends. It serves [customer](../project.md#term:customer)s and [guest](../project.md#term:guest)s, who
exercise their rights through the privacy page of the [account](accounts.md#term:account) or by writing to a [support agent](../project.md#term:staff), and the staff who answer them.
The rights, periods and checks it applies are those of the accounts domain; this document says how the shop carries
them out.

Not in scope: giving and withdrawing a [marketing consent](accounts.md#term:marketing%20consent) (accounts domain); registration, login and the change of the
email address of an account (registration and login); requests for restriction or objection (see Open issues);
personal data breaches.

# Terms

- **data export**: the copy of a person's [personal data](accounts.md#term:personal%20data) that the shop provides on a [personal data request](accounts.md#term:personal%20data%20request) for access or
  portability: a JSON file and a PDF with the same content, as [Data export as JSON and PDF](#d48520e2-b608-4944-b844-53cfc74688a7) describes.
- **erasure warning**: the email the shop sends to the address of an [account](accounts.md#term:account) 30 days before the [erasure](accounts.md#term:erasure) of an
  [inactive account](accounts.md#term:inactive%20account), naming the date of the erasure.
- **request record**: the record the shop keeps of one [personal data request](accounts.md#term:personal%20data%20request): the date it was received, its due date, the
  right exercised, the check of the requester, the answer and the date the answer was sent.

# Rules

## Reasons when no action is taken

- ID: 794d6e9f-0104-4f52-a9bc-57aad951d9cd

- Statement: Where the controller does not take action on a [personal data request](accounts.md#term:personal%20data%20request), it informs the data subject without delay
  and at the latest within one month of receipt of the reasons, and of the possibility of lodging a complaint with a
  supervisory authority and seeking a judicial remedy.
- Source: Regulation (EU) 2016/679, Article 12(4)[^gdpr]

## Right to data portability

- ID: 0b1a8924-860b-4cec-bb94-c2ee03d70249

- Statement: The data subject may receive the [personal data](accounts.md#term:personal%20data) concerning them that they provided to the controller in a
  structured, commonly used and machine-readable format and transmit them to another controller, where the processing
  rests on [consent](accounts.md#term:consent) or on a contract and is carried out by automated means; they may have them transmitted directly
  between controllers where technically feasible. The right does not adversely affect the rights and freedoms of others.
- Rationale: The right serves "to further strengthen the control over his or her own data" (recital 68).[^gdpr]
- Source: Regulation (EU) 2016/679, Article 20(1), (2) and (4), recital 68[^gdpr]

## Recipients told of a rectification or erasure

- ID: 3906b5a2-7826-49b2-8f0c-db6f0c2e15c3

- Statement: The controller communicates each rectification or [erasure](accounts.md#term:erasure) of [personal data](accounts.md#term:personal%20data) to each recipient to whom the
  data were disclosed, unless this proves impossible or involves disproportionate effort, and tells the data subject
  about those recipients on request.
- Source: Regulation (EU) 2016/679, Article 19[^gdpr]

# Decisions

## Data export as JSON and PDF

- ID: d48520e2-b608-4944-b844-53cfc74688a7

- Statement: The shop answers a request under [Right of access](accounts.md#1c6fa9e7-a913-4f1c-9bac-57a7438d0bb2) or [Right to data portability](#0b1a8924-860b-4cec-bb94-c2ee03d70249) with one [data export](#term:data%20export): a JSON file with every
  item of [personal data](accounts.md#term:personal%20data) it holds about the person, and a PDF that shows the same data with the purposes, recipients, storage
  periods and source. It is offered for download behind an emailed link, never attached to an email. The shop offers
  no direct transmission to another controller.
- Rationale: JSON keeps [orders](../ordering/ordering.md#term:order) with their items, [payments](../payments/payments.md#term:payment) and messages in one structure that other systems read; the
  PDF serves a reader without tools. A link keeps the copy out of the mailbox and of every mail server on the way.
- Alternatives: CSV files: orders, items and payments split into flat tables lose their links; rejected. A PDF only:
  not machine-readable, so no answer under [Right to data portability](#0b1a8924-860b-4cec-bb94-c2ee03d70249); rejected. An email attachment: the copy stays in the mailbox
  and large exports bounce; rejected. Direct transmission: shops share no interface to send it to, so it is not
  technically feasible; rejected for now.
- Consequences: One export answers both rights; the person passes the JSON file on to another shop themselves.

## Past orders keep the data they were placed with

- ID: 14e8276c-b066-470d-8ec0-fef7d750ae7f

- Statement: The shop reads "inaccurate" in [Right to rectification](accounts.md#8f0d743e-c500-4199-b81b-0527c17adc01) as wrong when recorded. A name or address recorded with a
  placed [order](../ordering/ordering.md#term:order) is corrected only when it was wrong at that time, such as a misspelt name or a wrong postcode; a later
  move or change of name changes the [account](accounts.md#term:account) and the orders placed after it, never earlier orders, their [invoices](../payments/payments.md#term:invoice) or
  the [retained records](accounts.md#term:retained%20record).
- Rationale: The data of a placed order record what was agreed, delivered and invoiced, and an invoice states the buyer
  as at its issue ([Content of an invoice](../payments/payments.md#b0899cc3-6edc-448f-a0ab-4e41f3afbcdb)).
- Alternatives: Rewrite every order with the new data: invoices and retained records would no longer show the sale as
  made; rejected. Never correct order data: a misspelt name would stay on an order and its invoice, against
  [Right to rectification](accounts.md#8f0d743e-c500-4199-b81b-0527c17adc01); rejected.
- Consequences: A misspelt name on an issued invoice is corrected as [Correction of an invoice and of VAT](../payments/payments.md#f94d0b7d-35e9-4ba2-8a07-80da2103be97) allows and [Details corrected by an invoice correction](../payments/invoices.md#3d00cb3e-e537-4441-be64-afd80d2ab53b) settles.

## Recipients told while they still act for an order

- ID: b649743b-c104-48f3-8701-348f2c0fb200

- Statement: The shop reads [Recipients told of a rectification or erasure](#3906b5a2-7826-49b2-8f0c-db6f0c2e15c3) as reaching the [carrier](../project.md#term:carrier) of each [parcel](../fulfilment/fulfilment.md#term:parcel) not yet delivered or returned to
  sender and the [payment provider](../project.md#term:payment%20provider) for each [payment](../payments/payments.md#term:payment) still authorised. For parcels and payments already finished, a notice is
  disproportionate effort; the shop names those recipients to the person in the [data export](#term:data%20export) and on request instead.
- Rationale: Only a recipient still acting for an [order](../ordering/ordering.md#term:order) uses the data. A notice about a parcel delivered years ago
  changes nothing the shop relies on and would mean one notice per order over the 10 years of [Retention of records after erasure](accounts.md#b9e9e9c2-e42f-44ba-9068-40aad9396b90).
- Alternatives: Notify the recipients of every order the person ever placed: one notice per past order, with no effect
  on a delivery or a payment; rejected. Notify none: [Recipients told of a rectification or erasure](#3906b5a2-7826-49b2-8f0c-db6f0c2e15c3) obliges the shop; rejected.

# Use cases

## Get a copy of my data

- Actor: [customer](../project.md#term:customer)

1. The customer opens the privacy page of the account while logged in and asks for a copy of the data.
2. The shop records the request with its due date ([Record each personal data request](#224ad98a-a014-475e-bd4b-301ba31ceff5)).
   - Example: received on Wednesday 3 March 2027, the request is due on Monday 5 April 2027, 24:00 Berlin time, since
     3 April 2027 is a Saturday.
3. The shop prepares the data export and emails a download link to the account's verified email address ([Provide the data export](#44b7219c-c10b-4a60-9d4b-29972aa14341)).
4. The customer downloads the JSON file and the PDF.

Extensions:

- 1a. The customer writes to a support agent from another email address: the support agent records the request
  ([Record each personal data request](#224ad98a-a014-475e-bd4b-301ba31ceff5)) and the shop sends a confirmation link to the account's address ([Confirm the requester by an emailed link](#444e6330-8b87-45c7-a6a1-82d1c6bf2a88)); resume at 3 once the link
  is opened.
- 1b. The confirmation link expires unopened after 7 days: the shop tells the requester why it does not act
  ([Answer with reasons where no action is taken](#dec75d38-3533-47c0-98c4-3eccca2a7aae)); the use case ends.
- 4a. The download link is not used within 7 days: the shop deletes the export ([Provide the data export](#44b7219c-c10b-4a60-9d4b-29972aa14341)); the use case ends.

## Have my account erased

- Actor: [customer](../project.md#term:customer)

1. The customer, logged in, asks on the privacy page for the erasure of the account.
2. The shop records the request ([Record each personal data request](#224ad98a-a014-475e-bd4b-301ba31ceff5)).
3. The shop erases the login, password, name, saved addresses and marketing consent at once, and keeps the data of
   each order neither closed nor cancelled with that order alone ([Erase an account on request](#69027f55-5c5e-4243-8c15-6976a24cd43d)).
   - Example: on 1 March 2027 the customer has one order delivered on 22 February 2027 and still in its returns
     period; that order keeps the delivery address until it is closed, then only its retained records remain.
4. The shop passes the erasure to the carrier and the payment provider still acting for the customer's orders
   ([Tell recipients of a correction or an erasure](#93c4a70b-0860-42c4-be6c-b29a702226da)).
5. The shop emails the customer which retained records it keeps, until when, and why ([Answer with reasons where no action is taken](#dec75d38-3533-47c0-98c4-3eccca2a7aae)).

# Requirements

## Record each personal data request

- ID: 224ad98a-a014-475e-bd4b-301ba31ceff5

- Statement: When a [personal data request](accounts.md#term:personal%20data%20request) reaches the shop, through the privacy page of the [account](accounts.md#term:account), by email or by any
  other channel, the shop MUST create a [request record](#term:request%20record) with the date received, the due date as [Counting the month of a personal data request](accounts.md#b1d2290d-584b-4c58-99cd-5b2771127f64) computes it, the
  right exercised and the email address it concerns. A [support agent](../project.md#term:staff) MUST enter a request received outside the privacy page
  into a request record by the end of the next working day of [Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c), with the date it arrived. When the right
  exercised is unclear, the support agent MUST ask the requester by email and keep the date received. The shop MUST
  keep each request record for 3 years after the answer is sent, then delete it.
- Rationale: Carries out [Time limit for answering a personal data request](accounts.md#df8e6993-ee06-45f5-a0e4-fda1f0dfdf71) and [Counting the month of a personal data request](accounts.md#b1d2290d-584b-4c58-99cd-5b2771127f64): the month runs from receipt by any channel, so the record keeps
  the date of arrival. 3 years is the regular limitation period of German law[^bgb195] for a claim about the answer;
  after it the record has no purpose ([Data minimisation and storage limitation](accounts.md#732bc560-91aa-408d-ad19-7565d64e9fd8)).

## Confirm the requester by an emailed link

- ID: 444e6330-8b87-45c7-a6a1-82d1c6bf2a88

- Statement: When a [personal data request](accounts.md#term:personal%20data%20request) needs the check of [Checking who makes a request](accounts.md#e2d04580-276d-45d2-adc4-5a1788bd761d), the shop MUST send a confirmation link to the [account](accounts.md#term:account)'s
  [verified email address](accounts.md#term:verified%20email%20address), or to the address of the [guest](../project.md#term:guest) [orders](../ordering/ordering.md#term:order) it concerns, and MUST act on the request only once the link is
  opened. The link MUST expire 7 days after sending; when it expires unopened, the shop MUST act on nothing and answer
  as [Answer with reasons where no action is taken](#dec75d38-3533-47c0-98c4-3eccca2a7aae) requires. A request made while logged in, or sent from the account's verified email address, needs no
  link.
- Rationale: Carries out [Checking who makes a request](accounts.md#e2d04580-276d-45d2-adc4-5a1788bd761d). 7 days leave time to find the email and still answer within the month of [Counting the month of a personal data request](accounts.md#b1d2290d-584b-4c58-99cd-5b2771127f64),
  which runs during the check.

## Provide the data export

- ID: 44b7219c-c10b-4a60-9d4b-29972aa14341

- Statement: When a request for access or portability is confirmed, or needs no confirmation, the shop MUST prepare the
  [data export](#term:data%20export) within 24 hours and email a link to it to the address of [Confirm the requester by an emailed link](#444e6330-8b87-45c7-a6a1-82d1c6bf2a88), or to the [account](accounts.md#term:account)'s [verified email address](accounts.md#term:verified%20email%20address). The
  export MUST hold all [personal data](accounts.md#term:personal%20data) the shop keeps about the account, or about the [guest](../project.md#term:guest) [orders](../ordering/ordering.md#term:order) of that address, [retained records](accounts.md#term:retained%20record)
  included, with the purposes, recipients, storage periods and source, and MUST name the [carrier](../project.md#term:carrier) and the [payment provider](../project.md#term:payment%20provider)
  among the recipients. The link MUST open the download for 7 days from sending; then the shop MUST delete the export.
  When the export cannot be prepared, the shop MUST list the request for a [support agent](../project.md#term:staff), who MUST provide it by the due date.
- Rationale: Carries out [Right of access](accounts.md#1c6fa9e7-a913-4f1c-9bac-57a7438d0bb2), [Right to data portability](#0b1a8924-860b-4cec-bb94-c2ee03d70249), [Data export as JSON and PDF](#d48520e2-b608-4944-b844-53cfc74688a7) and [Recipients told while they still act for an order](#b649743b-c104-48f3-8701-348f2c0fb200). 24 hours leave time to collect the data from every
  system and answer well within the month; the 7-day link keeps no copy longer than needed to fetch it ([Data minimisation and storage limitation](accounts.md#732bc560-91aa-408d-ad19-7565d64e9fd8)).

## Correct account data in the account

- ID: 3f369847-bcf2-4fa3-a3ca-0e3a8d876029

- Statement: The [account](accounts.md#term:account) settings MUST let a logged-in [customer](../project.md#term:customer) change the name and the saved addresses at any time,
  with effect from saving, and the email address as [One verified email address per account](accounts.md#f309d3b6-73f2-456e-907d-385e0b24dcec) requires. An empty name, or an address without
  street, postcode, town or country, MUST be refused with a message naming the field, and the old value kept. A change
  MUST NOT alter the names and addresses recorded with [orders](../ordering/ordering.md#term:order) already placed, which [Correct order data on request](#643ccd11-f65b-4fd9-808c-0691b95bd940) covers.
- Rationale: Carries out [Right to rectification](accounts.md#8f0d743e-c500-4199-b81b-0527c17adc01) without a request or a wait, and [Past orders keep the data they were placed with](#14e8276c-b066-470d-8ec0-fef7d750ae7f).

## Correct order data on request

- ID: 643ccd11-f65b-4fd9-808c-0691b95bd940

- Statement: When a confirmed [personal data request](accounts.md#term:personal%20data%20request) asks to correct data that the [customer](../project.md#term:customer) cannot change in the [account](accounts.md#term:account)
  settings, such as a name recorded with an [order](../ordering/ordering.md#term:order), a [support agent](../project.md#term:staff) MUST correct it by the due date where it was wrong when
  recorded, and MUST refuse the correction as [Answer with reasons where no action is taken](#dec75d38-3533-47c0-98c4-3eccca2a7aae) requires where it was right when recorded. An issued [invoice](../payments/payments.md#term:invoice)
  MUST be corrected only as [Correction of an invoice and of VAT](../payments/payments.md#f94d0b7d-35e9-4ba2-8a07-80da2103be97) allows.
- Rationale: Carries out [Right to rectification](accounts.md#8f0d743e-c500-4199-b81b-0527c17adc01) as [Past orders keep the data they were placed with](#14e8276c-b066-470d-8ec0-fef7d750ae7f) reads it; the invoice keeps the content [Content of an invoice](../payments/payments.md#b0899cc3-6edc-448f-a0ab-4e41f3afbcdb) requires, and is corrected as [Correct the recipient's details on request](../payments/invoices.md#77a1427e-8b61-47b3-8fcc-b2c6ef3691bc) requires.

## Erase an account on request

- ID: 69027f55-5c5e-4243-8c15-6976a24cd43d

- Statement: When a [customer](../project.md#term:customer)'s request for the [erasure](accounts.md#term:erasure) of the [account](accounts.md#term:account) is confirmed, or needs no confirmation, the
  shop MUST at once erase its login, password, name, saved addresses and [marketing consent](accounts.md#term:marketing%20consent) and end every [login session](registration-login.md#term:login%20session), keep the
  data of each [order](../ordering/ordering.md#term:order) neither closed nor cancelled with that order alone, and reduce that order to its [retained records](accounts.md#term:retained%20record) within
  24 hours of its being closed or cancelled. When the erasure fails in any system, the shop MUST list the request for a
  [support agent](../project.md#term:staff), who MUST complete it by the due date.
- Rationale: Carries out [Erasure on request does not wait for open orders](accounts.md#fa92445f-3da9-42f9-b828-97f1195c057d), [Right to erasure and its limits](accounts.md#b31b40be-7533-4770-9802-7c128290947e) and [Retention of records after erasure](accounts.md#b9e9e9c2-e42f-44ba-9068-40aad9396b90). Ending the sessions keeps a logged-in device from showing
  erased data; 24 hours after closing leaves the order's data no longer than the order needs ([Data minimisation and storage limitation](accounts.md#732bc560-91aa-408d-ad19-7565d64e9fd8)).

## Erase guest order data on request

- ID: 76f038d5-bfe8-4106-b461-bdc2dcecb688

- Statement: When a [guest](../project.md#term:guest)'s request for the [erasure](accounts.md#term:erasure) of the data of the guest [orders](../ordering/ordering.md#term:order) of an email address is
  confirmed, the shop MUST reduce each of those orders that is closed or cancelled to its [retained records](accounts.md#term:retained%20record) at once, and each
  other one within 24 hours of its being closed or cancelled. It MUST NOT touch an order of an [account](accounts.md#term:account) with the same
  address.
- Rationale: Carries out [Guest orders stay apart from accounts](accounts.md#cab00cd9-9cdc-4fa4-a9ed-9b15b0dee847), [Checking who makes a request](accounts.md#e2d04580-276d-45d2-adc4-5a1788bd761d) and [Right to erasure and its limits](accounts.md#b31b40be-7533-4770-9802-7c128290947e); an open guest order still needs its data for delivery,
  withdrawal and [refund](../payments/payments.md#term:refund), as [Erasure on request does not wait for open orders](accounts.md#fa92445f-3da9-42f9-b828-97f1195c057d) holds for an account.

## Warn before erasing an inactive account

- ID: d143c265-7e46-4fb8-9e66-2d224afe5e32

- Statement: On the 30th day before the [erasure](accounts.md#term:erasure) of an [inactive account](accounts.md#term:inactive%20account), counted as [Inactivity counted from the last login](accounts.md#4f2e7f01-eee9-4e78-8be5-4954c32c7efa) says, the shop MUST send the
  [erasure warning](#term:erasure%20warning) to the [account](accounts.md#term:account)'s [verified email address](accounts.md#term:verified%20email%20address), stating the date of the erasure as [State deadlines as a date in Berlin time](../project.md#bf8669d0-892a-4d75-a818-be0e8862a2ce) requires and that a login
  before it keeps the account. When the warning cannot be delivered, the shop MUST record the bounce with the account,
  keep the date of the erasure and list nothing for a [support agent](../project.md#term:staff).
- Rationale: Carries out [Erasure of inactive accounts](accounts.md#02673ca8-a0e7-4981-bad0-25a6319591af), [Inactivity counted from the last login](accounts.md#4f2e7f01-eee9-4e78-8be5-4954c32c7efa) and [An undeliverable warning does not stop the erasure](accounts.md#bd30618f-7c22-42f9-815f-7cc0b089e968). The email follows [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe) except for its listing
  for a support agent, which [An undeliverable warning does not stop the erasure](accounts.md#bd30618f-7c22-42f9-815f-7cc0b089e968) leaves out (see Open issues).

## Erase an inactive account on its date

- ID: 319afa22-b198-4d53-94c0-55e456f177a4

- Statement: At 24:00 Europe/Berlin of the date named in the [erasure warning](#term:erasure%20warning), the shop MUST erase the login, password, name,
  saved addresses and [marketing consent](accounts.md#term:marketing%20consent) of the [account](accounts.md#term:account) and reduce its [orders](../ordering/ordering.md#term:order) to their [retained records](accounts.md#term:retained%20record), unless a successful login
  happened after the warning was sent; such a login MUST cancel the [erasure](accounts.md#term:erasure) and start the 3 years of [Inactivity counted from the last login](accounts.md#4f2e7f01-eee9-4e78-8be5-4954c32c7efa)
  again from its date. When the erasure fails, the shop MUST retry it each day and list the account for a [support agent](../project.md#term:staff)
  after the second failure.
- Rationale: Carries out [Erasure of inactive accounts](accounts.md#02673ca8-a0e7-4981-bad0-25a6319591af) and [Inactivity counted from the last login](accounts.md#4f2e7f01-eee9-4e78-8be5-4954c32c7efa); an account with an order neither closed nor cancelled is not yet an
  [inactive account](accounts.md#term:inactive%20account), so no open order is affected.

## Tell recipients of a correction or an erasure

- ID: 93c4a70b-0860-42c4-be6c-b29a702226da

- Statement: When the shop corrects or erases a person's name, email address or postal address, it MUST pass the
  change on the same day to the [carrier](../project.md#term:carrier) of each [parcel](../fulfilment/fulfilment.md#term:parcel) of that person's [orders](../ordering/ordering.md#term:order) not yet delivered or returned to
  sender, and to the [payment provider](../project.md#term:payment%20provider) for each of their [payments](../payments/payments.md#term:payment) in the [payment state](../payments/payments.md#term:payment%20state) authorised. When passing it fails, the shop MUST
  list it for a [support agent](../project.md#term:staff), who MUST send it to the recipient by email by the end of the next working day of [Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c).
- Rationale: Carries out [Recipients told of a rectification or erasure](#3906b5a2-7826-49b2-8f0c-db6f0c2e15c3) as [Recipients told while they still act for an order](#b649743b-c104-48f3-8701-348f2c0fb200) reads it; it follows [Correct account data in the account](#3f369847-bcf2-4fa3-a3ca-0e3a8d876029), [Correct order data on request](#643ccd11-f65b-4fd9-808c-0691b95bd940), [Erase an account on request](#69027f55-5c5e-4243-8c15-6976a24cd43d), [Erase guest order data on request](#76f038d5-bfe8-4106-b461-bdc2dcecb688) and
  [Erase an inactive account on its date](#319afa22-b198-4d53-94c0-55e456f177a4), which make the changes.

## Answer with reasons where no action is taken

- ID: dec75d38-3533-47c0-98c4-3eccca2a7aae

- Statement: When the shop does not act on a [personal data request](accounts.md#term:personal%20data%20request), or acts on part of it only, as for an expired check of
  [Confirm the requester by an emailed link](#444e6330-8b87-45c7-a6a1-82d1c6bf2a88), a correction refused under [Correct order data on request](#643ccd11-f65b-4fd9-808c-0691b95bd940) or [retained records](accounts.md#term:retained%20record) kept after an [erasure](accounts.md#term:erasure), it MUST tell the requester by
  email, by the due date, the reasons, for retained records each kind and the end of its period as [Retention of records after erasure](accounts.md#b9e9e9c2-e42f-44ba-9068-40aad9396b90) sets
  it, and that they may lodge a complaint with a supervisory authority and seek a judicial remedy. An answer to an
  unconfirmed request MUST hold no [personal data](accounts.md#term:personal%20data) beyond what the requester gave.
- Rationale: Carries out [Reasons when no action is taken](#794d6e9f-0104-4f52-a9bc-57aad951d9cd) and [Right to erasure and its limits](accounts.md#b31b40be-7533-4770-9802-7c128290947e), whose limits are why retained records stay; an unconfirmed requester may not
  be the person the data concern ([Checking who makes a request](accounts.md#e2d04580-276d-45d2-adc4-5a1788bd761d)).

## Delete retained records when their period ends

- ID: 199cfa23-067e-4a7b-8fd7-a70b871f620d

- Statement: In January of each year, the shop MUST delete every [retained record](accounts.md#term:retained%20record) whose period under [Retention of records after erasure](accounts.md#b9e9e9c2-e42f-44ba-9068-40aad9396b90) ended in
  the previous calendar year, except one that [finance staff](../project.md#term:staff) have marked as under a legal dispute or a tax audit; a marked
  record MUST be deleted in the January after the mark is removed. When a deletion fails, the shop MUST list the record
  for finance staff, who MUST have it deleted by the end of February.
- Rationale: Carries out [Retention of records after erasure](accounts.md#b9e9e9c2-e42f-44ba-9068-40aad9396b90) and [Data minimisation and storage limitation](accounts.md#732bc560-91aa-408d-ad19-7565d64e9fd8). One deletion run a year matches the policy's January deletion, also for
  records released from a dispute or an audit; invoices among them follow [Keep invoices for their retention period](../payments/invoices.md#83d91d91-0d1e-464c-9698-805fab270c6a).

# Open issues

- [Warn before erasing an inactive account](#d143c265-7e46-4fb8-9e66-2d224afe5e32) leaves out, for an undeliverable [erasure warning](#term:erasure%20warning), the listing for a [support agent](../project.md#term:staff) that [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe) prescribes for
  every message the bundle obliges the shop to send; that requirement does not yet exclude the case and reference
  [Warn before erasing an inactive account](#d143c265-7e46-4fb8-9e66-2d224afe5e32). Affects: [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe), [Warn before erasing an inactive account](#d143c265-7e46-4fb8-9e66-2d224afe5e32)
- No requirement says what the shop does with a [personal data request](accounts.md#term:personal%20data%20request) for restriction of processing or for objection (Regulation
  (EU) 2016/679, Articles 18 and 21)[^gdpr]; [Record each personal data request](#224ad98a-a014-475e-bd4b-301ba31ceff5) only records it. The candidates: a [support agent](../project.md#term:staff) answers each one by
  hand within the month, or the privacy page offers them as for access and erasure. Affects: [Record each personal data request](#224ad98a-a014-475e-bd4b-301ba31ceff5)

[^gdpr]: Regulation (EU) 2016/679, General Data Protection Regulation https://eur-lex.europa.eu/eli/reg/2016/679/oj
[^bgb195]: Bürgerliches Gesetzbuch (BGB) § 195, Regelmäßige Verjährungsfrist https://www.gesetze-im-internet.de/bgb/__195.html
