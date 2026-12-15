---
type: Domain
title: Accounts
description: Customer accounts, consent to advertising email, and the personal data of customers and guests of the Nordlys Home shop, from collection to erasure.
sources:
  - id: gdpr
    resource: https://eur-lex.europa.eu/eli/reg/2016/679/oj
    title: Regulation (EU) 2016/679, General Data Protection Regulation
  - id: eprivacy
    resource: https://eur-lex.europa.eu/eli/dir/2002/58/oj
    title: Directive 2002/58/EC on privacy and electronic communications
  - id: uwg7
    resource: https://www.gesetze-im-internet.de/uwg_2004/__7.html
    title: Gesetz gegen den unlauteren Wettbewerb (UWG) § 7, Unzumutbare Belästigungen
  - id: reg1182
    resource: https://eur-lex.europa.eu/eli/reg/1971/1182/oj
    title: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits
  - id: ao147
    resource: https://www.gesetze-im-internet.de/ao_1977/__147.html
    title: Abgabenordnung (AO) § 147, Ordnungsvorschriften für die Aufbewahrung von Unterlagen
  - id: bgb195
    resource: https://www.gesetze-im-internet.de/bgb/__195.html
    title: Bürgerliches Gesetzbuch (BGB) § 195, Regelmäßige Verjährungsfrist
  - id: accountpolicy
    resource: https://example.com/shop/policy/accounts.md
    title: Nordlys Home account policy
  - id: retentionpolicy
    resource: https://example.com/shop/policy/data-retention.md
    title: Nordlys Home data retention policy
status: draft
---

# Purpose

The accounts domain covers what the shop knows about the people who buy from it and on what terms it keeps that
knowledge: customer accounts, consent to advertising email, and the personal data of customers and guests from
collection to erasure. It serves those customers and guests, the support agents who answer their requests, and the
other domains, which read an account's email address and addresses but do not decide how long they are kept.

Its features are registration and login (registration, login, password reset, guest orders) and personal data
(access, correction, erasure, retention, inactive accounts). Consent to advertising email has no feature document; its
requirements are here.

Not in scope: the content, numbering and tax retention of invoices (payments), beyond which records survive an
erasure; the data the payment provider holds; cookies and the measurement of visits; the data of the company's
employees; the content and schedule of advertising email; personal data breaches (see Open issues).

# Terms

- **account**: the record by which the shop knows a [customer](../project.md#term:customer): one [verified email address](#term:verified%20email%20address), which is
  also the login name, a password, a name, saved addresses, a [marketing consent](#term:marketing%20consent) if given, and the customer's
  [orders](../ordering/ordering.md#term:order). It exists from registration until its [erasure](#term:erasure).
- **verified email address**: an email address whose holder opened, before it expired, a link the shop sent to it,
  which shows that the holder controls the mailbox.
- **personal data**: any information relating to an identified or identifiable natural person (Regulation (EU)
  2016/679, Article 4(1)); in the shop, the names, email and postal addresses, [orders](../ordering/ordering.md#term:order), [payments](../payments/payments.md#term:payment), messages and login
  times of [customers](../project.md#term:customer) and [guests](../project.md#term:guest).
- **consent**: a freely given, specific, informed and unambiguous indication, by a statement or a clear affirmative
  action, that a person agrees to the processing of their [personal data](#term:personal%20data) for one purpose, as [Conditions for consent](#df4978a5-ec35-4d79-9d75-416002584040)
  describes it.
- **marketing consent**: the [consent](#term:consent) of a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest) to receive the shop's
  advertising email, such as the newsletter, offers and requests for product reviews, at one email address, from the
  opening of its confirmation link until its withdrawal or the [erasure](#term:erasure) of the address.
- **personal data request**: a request by which a [customer](../project.md#term:customer), a [guest](../project.md#term:guest) or a former customer exercises a
  right of Regulation (EU) 2016/679, Articles 15 to 21, over their [personal data](#term:personal%20data) (access, rectification,
  erasure, restriction, portability, objection), by any channel and to any member of [staff](../project.md#term:staff).
- **inactive account**: an [account](#term:account) with no successful login for 3 years, counted as [Inactivity counted from the last login](#4f2e7f01-eee9-4e78-8be5-4954c32c7efa) says.
- **erasure**: the deletion of the [personal data](#term:personal%20data) of an [account](#term:account) or a [guest](../project.md#term:guest)'s order such that
  neither the shop nor its [staff](../project.md#term:staff) can restore it, except the [retained records](#term:retained%20record).
- **retained record**: a record holding [personal data](#term:personal%20data) that survives an [erasure](#term:erasure) until its retention
  period ends, as [Retention of records after erasure](#b9e9e9c2-e42f-44ba-9068-40aad9396b90) lists them.

# Rules

## Lawful bases for processing

- ID: d8cd0ea4-cb98-4272-8352-621befe5fda0
- Statement: Processing of [personal data](#term:personal%20data) is lawful only where a basis applies, among them: the data subject
  gave [consent](#term:consent) for a specific purpose; it is necessary for a contract with the data subject or for steps at
  their request before one; it is necessary for a legal obligation of the controller; it is necessary for the
  controller's legitimate interests, unless the data subject's interests or rights override them.
- Source: Regulation (EU) 2016/679, Article 6(1)(a), (b), (c) and (f)[^gdpr]

## Conditions for consent

- ID: df4978a5-ec35-4d79-9d75-416002584040
- Statement: Where processing rests on [consent](#term:consent), the controller can demonstrate it. A request for consent within
  a declaration on other matters is clearly distinguishable from them. Consent may be withdrawn at any time, the data
  subject is told so before giving it, and withdrawing is as easy as giving; withdrawal leaves earlier processing
  lawful. Consent is not freely given where a contract is made conditional on consent it does not need. Silence,
  pre-ticked boxes or inactivity are no consent.
- Rationale: "Silence, pre-ticked boxes or inactivity should not therefore constitute consent."[^gdpr]
- Source: Regulation (EU) 2016/679, Articles 4(11) and 7(1) to (4), recital 32[^gdpr]

## Advertising by email

- ID: 39360890-fcde-4cf9-a034-84c4b55907a3
- Statement: Advertising by email without the addressee's prior express [consent](#term:consent) is an unreasonable nuisance.
  Without consent it is allowed only where a trader obtained a customer's address in connection with a sale of goods,
  uses it to advertise its own similar goods, the customer has not objected, and the customer is told clearly, at
  collection and with each use, that they may object at any time at no cost beyond basic transmission rates.
- Source: UWG § 7 Abs. 1 to 3[^uwg7]; Directive 2002/58/EC, Article 13(1) and (2)[^eprivacy]

## Time limit for answering a personal data request

- ID: df8e6993-ee06-45f5-a0e4-fda1f0dfdf71
- Statement: The controller informs the data subject of the action taken on a [personal data request](#term:personal%20data%20request) without
  undue delay and at the latest within one month of receipt. Where necessary, given the complexity and number of
  requests, it may extend this by two months, telling the data subject so with reasons within the first month.
  Answers are free of charge, except for manifestly unfounded or excessive requests. With reasonable doubts about the
  requester's identity, the controller may ask for the information needed to confirm it.
- Source: Regulation (EU) 2016/679, Article 12(3), (5) and (6)[^gdpr]

## Right of access

- ID: 1c6fa9e7-a913-4f1c-9bac-57a7438d0bb2
- Statement: The data subject may obtain confirmation whether [personal data](#term:personal%20data) concerning them are processed and,
  if so, access to them and to the purposes, categories, recipients, storage period and source. The controller
  provides a copy; for a request made electronically, in a commonly used electronic form unless asked otherwise.
- Source: Regulation (EU) 2016/679, Article 15(1) and (3)[^gdpr]

## Right to rectification

- ID: 8f0d743e-c500-4199-b81b-0527c17adc01
- Statement: The data subject may obtain without undue delay the rectification of inaccurate [personal data](#term:personal%20data)
  concerning them, and the completion of incomplete data.
- Source: Regulation (EU) 2016/679, Article 16[^gdpr]

## Right to erasure and its limits

- ID: b31b40be-7533-4770-9802-7c128290947e
- Statement: The data subject may obtain the [erasure](#term:erasure) of [personal data](#term:personal%20data) concerning them without undue
  delay where, among other grounds, the data are no longer necessary for their purpose, or the [consent](#term:consent) they
  rest on is withdrawn and no other ground applies. The right does not apply to the extent that processing is needed
  for a legal obligation under Union or member state law, or for legal claims.
- Source: Regulation (EU) 2016/679, Article 17(1)(a) and (b), 17(3)(b) and (e)[^gdpr]

## Data minimisation and storage limitation

- ID: 732bc560-91aa-408d-ad19-7565d64e9fd8
- Statement: [Personal data](#term:personal%20data) are limited to what is necessary for their purposes and are kept in
  a form that identifies the data subject no longer than those purposes need.
- Rationale: Storage is "limited to a strict minimum", and "time limits should be established by the controller for
  erasure or for a periodic review".[^gdpr]
- Source: Regulation (EU) 2016/679, Article 5(1)(c) and (e), recital 39[^gdpr]

## Erasure of inactive accounts

- ID: 02673ca8-a0e7-4981-bad0-25a6319591af
- Statement: An [account](#term:account) with no login for 3 years is erased; only a successful login counts as use. 30 days
  before the [erasure](#term:erasure) the shop warns the [customer](../project.md#term:customer) by email at the account's address, naming its date;
  a login before that date keeps the account, and the 3 years start again.
- Source: Nordlys Home account policy, sections 2.1, 2.2 and 3.1 to 3.3[^accountpolicy]

## Retention of records after erasure

- ID: b9e9e9c2-e42f-44ba-9068-40aad9396b90
- Statement: After an [erasure](#term:erasure), the shop keeps each [invoice](../payments/payments.md#term:invoice) and [credit note](../payments/payments.md#term:credit%20note) for 10 years from the end of the
  calendar year of issue, the [order](../ordering/ordering.md#term:order) and [payment](../payments/payments.md#term:payment) records that support it for the same period, and commercial
  correspondence about an order for 6 years from the end of the year it was sent or received. Each record holds only
  the data it needs, for an invoice the buyer's name and invoice address; one under a legal dispute or tax audit is
  kept until that ends. Records whose period ended are deleted in January of the following year.
- Source: Nordlys Home data retention policy, sections 2, 2.1, 2.2 and 3.1[^retentionpolicy]

# Decisions

## One verified email address per account

- ID: f309d3b6-73f2-456e-907d-385e0b24dcec
- Statement: An [account](#term:account) is identified by one email address, which is its login name; no two accounts share
  one, compared without letter case. An account can order only once its address is a [verified email address](#term:verified%20email%20address).
  A changed address takes effect when it is verified; until then the old one receives every message.
- Rationale: The shop sends every message by email ([Email for every message to a consumer](../project.md#f8205e06-ba89-4e03-ae3b-48607c2c91b0)), so the login name is where messages go, and
  verifying it shows that confirmations and deadlines reach the [customer](../project.md#term:customer).
- Alternatives: A separate user name: one more thing to forget, and the email address is still needed; rejected. A
  mobile number: the shop sends no text messages; rejected. Ordering before verification: a confirmation could go to a
  mistyped address of another person; rejected.
- Consequences: A household sharing one mailbox has one account. A customer who lost the mailbox cannot reset the
  password; see Open issues.

## Login with email address and password

- ID: a5b68cfb-c666-4e1c-b0ef-89d49302b738
- Statement: A [customer](../project.md#term:customer) logs in with the email address and a password; there is no social login and no login
  by an emailed link alone. A password is reset only through a link sent to the [verified email address](#term:verified%20email%20address).
- Rationale: A social login passes data on every login to another company, which needs its own basis under
  [Lawful bases for processing](#d8cd0ea4-cb98-4272-8352-621befe5fda0); a password is the least data that proves the customer, as [Data minimisation and storage limitation](#732bc560-91aa-408d-ad19-7565d64e9fd8) asks.
- Alternatives: Login through Google or Apple: data passed at every login, and the account lost with the provider
  account; rejected. Emailed link only: every login waits for mail delivery; rejected. A second factor on every login:
  a cost on every order for an account that holds no card data; rejected for now.
- Consequences: The registration and login feature sets password length, storage and the limit on failed logins.

## Guest orders stay apart from accounts

- ID: cab00cd9-9cdc-4fa4-a9ed-9b15b0dee847
- Statement: The shop keeps a [guest](../project.md#term:guest)'s data only with each guest [order](../ordering/ordering.md#term:order) (the email address and addresses given
  with it), builds no guest profile across orders, creates no [account](#term:account) for a guest, and attaches no guest order
  to an account, also one later registered with the same address.
- Rationale: A guest declined an account; joining orders by address would build that profile, against [Data minimisation and storage limitation](#732bc560-91aa-408d-ad19-7565d64e9fd8).
  Providers reissue abandoned addresses, so today's holder need not be the person who ordered.
- Alternatives: Attach guest orders to an account with the same [verified email address](#term:verified%20email%20address): a new holder of a
  reissued address would see another person's orders and addresses; rejected. Attach on request with the order number:
  a claim flow for orders whose details the person has by email; rejected for now.
- Consequences: A [personal data request](#term:personal%20data%20request) about guest orders is checked as a guest's ([Checking who makes a request](#e2d04580-276d-45d2-adc4-5a1788bd761d)).

## Advertising email only with consent

- ID: d824b78c-7080-44b6-b1a4-33477f4fd03d
- Statement: The shop sends advertising email only to an address with a [marketing consent](#term:marketing%20consent) and does not use the
  existing-customer exception of [Advertising by email](#39360890-fcde-4cf9-a034-84c4b55907a3); requests for product reviews count as advertising.
- Rationale: The exception needs an objection notice in every email and a judgement, across furniture, lighting,
  textiles and kitchenware, of which goods are similar; [consent](#term:consent) is one basis, proved and withdrawn the same way
  for [customers](../project.md#term:customer) and [guests](../project.md#term:guest).
- Alternatives: The exception for offers from the range a customer bought from: per-email notices and range checks,
  guests treated apart; rejected. Review requests as order messages: asking to praise a product promotes it; rejected.
- Consequences: Order, payment, delivery, return and account messages are not advertising and follow
  [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe) without consent.

## Double opt-in for marketing consent

- ID: 71d65dc1-dd74-47e1-a12c-17a66a4015cb
- Statement: A [marketing consent](#term:marketing%20consent) takes two steps: the person ticks an unticked box that names advertising email
  and how to withdraw, then opens a link the shop sends to the address. The consent exists from the opening.
- Rationale: [Conditions for consent](#df4978a5-ec35-4d79-9d75-416002584040) requires the shop to demonstrate [consent](#term:consent); a ticked box shows only that someone typed an
  address, perhaps mistyped or another's; the opened link shows the mailbox holder agreed.
- Alternatives: The box alone: the holder's consent cannot be shown; rejected. A pre-ticked box: no consent under
  [Conditions for consent](#df4978a5-ec35-4d79-9d75-416002584040); rejected. Consent as a condition of ordering: not freely given; rejected.

## Checking who makes a request

- ID: e2d04580-276d-45d2-adc4-5a1788bd761d
- Statement: A [personal data request](#term:personal%20data%20request) made while logged in, or sent from the [account](#term:account)'s
  [verified email address](#term:verified%20email%20address), is the account holder's. Any other request about an account, and every request about
  guest [orders](../ordering/ordering.md#term:order), is confirmed through a link sent to the account's address or to the address of the guest orders, and
  then covers that account or only the guest orders placed with that address. No identity document is asked for.
- Rationale: [Time limit for answering a personal data request](#df8e6993-ee06-45f5-a0e4-fda1f0dfdf71) allows asking for what confirms identity, and the mailbox is what the shop knows of every
  [customer](../project.md#term:customer) and [guest](../project.md#term:guest); an identity document adds data with no other use, against [Data minimisation and storage limitation](#732bc560-91aa-408d-ad19-7565d64e9fd8).
- Alternatives: A copy of an identity document: more data than the shop holds; rejected. Questions about past orders
  by phone: easy for a household member; rejected. No check: a stranger could obtain a customer's addresses; rejected.
- Consequences: A person who cannot open the link is not served by this check; see Open issues.

## Counting the month of a personal data request

- ID: b1d2290d-584b-4c58-99cd-5b2771127f64
- Statement: The month of [Time limit for answering a personal data request](#df8e6993-ee06-45f5-a0e4-fda1f0dfdf71) runs from the date in Europe/Berlin on which a [personal data request](#term:personal%20data%20request)
  reaches the shop by any channel, a [support agent](../project.md#term:staff)'s mailbox included. It ends at 24:00 Europe/Berlin
  on the same date of the next month, or that month's last day when it has no such date, moved to the next working
  day of [Working days](../project.md#a7c6cf77-66d9-4703-9a24-a98e0c77021c) when needed. It also runs while the check of [Checking who makes a request](#e2d04580-276d-45d2-adc4-5a1788bd761d) is pending.
- Rationale: Regulation (EEC, Euratom) No 1182/71, Article 3(2)(c) and 3(4), counts months this way[^reg1182], and
  the shop counts as for days ([Berlin time and one count for every period](../project.md#5cbc7073-86b8-447f-88b3-9475e8a1f448), [Periods counted in days](../project.md#591a0372-76a1-4c99-be04-16ac05176ad7)). Running during the check keeps every due date known
  at receipt.
- Alternatives: 30 days: a day early after a 31-day month, two days late in February; rejected. Counting from the
  identity check: an unconfirmed request would never fall due; rejected.
- Consequences: A request received on Sunday 31 January 2027 is due on Monday 1 March 2027, 24:00 Berlin time, since
  28 February 2027 is a Sunday; it is told as [State deadlines as a date in Berlin time](../project.md#bf8669d0-892a-4d75-a818-be0e8862a2ce) requires.

## Inactivity counted from the last login

- ID: 4f2e7f01-eee9-4e78-8be5-4954c32c7efa
- Statement: The 3 years of [Erasure of inactive accounts](#02673ca8-a0e7-4981-bad0-25a6319591af) run from the date in Europe/Berlin of the last successful login, or of the
  registration when there was none, and end on the same date 3 years later (28 February for 29 February); the warning
  goes out on the 30th day before. Opened emails and guest orders with the same address do not count. An
  [account](#term:account) with an [order](../ordering/ordering.md#term:order) neither closed nor cancelled becomes an [inactive account](#term:inactive%20account) only once that order
  is closed or cancelled.
- Rationale: The policy names logins, which the shop records; email opens could be recorded only by tracking it does
  not do. An order in progress still needs the account.
- Alternatives: Any activity, such as an opened email: needs tracking; rejected. The last order: a customer who logs in
  only to change an address would lose the account; rejected.
- Consequences: Last login on 15 March 2027: warning on 13 February 2030, [erasure](#term:erasure) at the end of 15 March 2030.

## An undeliverable warning does not stop the erasure

- ID: bd30618f-7c22-42f9-815f-7cc0b089e968
- Statement: The [erasure](#term:erasure) of an [inactive account](#term:inactive%20account) goes ahead on its date when the warning of [Erasure of inactive accounts](#02673ca8-a0e7-4981-bad0-25a6319591af)
  cannot be delivered; the shop tries no other channel.
- Rationale: An abandoned mailbox usually explains both the inactivity and the bounce; waiting for a delivered warning
  would keep such accounts for ever, against [Data minimisation and storage limitation](#732bc560-91aa-408d-ad19-7565d64e9fd8); the shop writes only by email ([Email for every message to a consumer](../project.md#f8205e06-ba89-4e03-ae3b-48607c2c91b0)).
- Alternatives: Keep the account until a warning is delivered: never erased; rejected. A letter to the invoice address:
  the shop sends no letters; rejected.
- Consequences: The bounce is recorded but not listed for a [support agent](../project.md#term:staff), unlike order messages under
  [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe).

## Erasure on request does not wait for open orders

- ID: fa92445f-3da9-42f9-b828-97f1195c057d
- Statement: When a [customer](../project.md#term:customer) asks for the [erasure](#term:erasure) of the [account](#term:account), the shop erases its login,
  password, saved addresses and [marketing consent](#term:marketing%20consent) at once, keeps the data of each [order](../ordering/ordering.md#term:order) neither closed nor
  cancelled with that order alone, as for a guest order, until it is closed or cancelled, and then reduces it to the
  [retained records](#term:retained%20record).
- Rationale: Data an order in progress ([Delivered orders closed 14 days after the returns period](../ordering/ordering.md#9ae7644a-bdb4-4672-a151-fdeed7806533)) needs, for delivery, [return period](../fulfilment/fulfilment.md#term:return%20period) and [refund](../payments/payments.md#term:refund), remains necessary for the
  contract, so [Right to erasure and its limits](#b31b40be-7533-4770-9802-7c128290947e) does not reach it; the rest is erased within the month of [Time limit for answering a personal data request](#df8e6993-ee06-45f5-a0e4-fda1f0dfdf71).
- Alternatives: Refuse while an order is open: a 30-day return period ([Return period of 30 days](../fulfilment/fulfilment.md#4c1a42c0-2912-48af-ace2-477504b44218)) could push the erasure past the month; rejected.
  Erase open orders too: the shop could no longer deliver, refund or take a withdrawal; rejected.
- Consequences: The customer can no longer log in; messages about open orders go to the address recorded with each.

# Requirements

## Confirm marketing consent by double opt-in

- ID: 1f58a2ca-0143-48d1-81e8-5d8ee175ea3d
- Statement: When a [customer](../project.md#term:customer) or a [guest](../project.md#term:guest) ticks the box for advertising email, in [checkout](../ordering/ordering.md#term:checkout), in the
  account or on the newsletter form, the shop MUST send a confirmation email with a link to the address given and MUST
  record a [marketing consent](#term:marketing%20consent) only when the link is opened within 7 days of sending. The box MUST be unticked by
  default and MUST NOT be a condition of registering or ordering. A link opened after 7 days, or never, MUST leave no
  consent recorded; a link opened for an address that already has a consent MUST record nothing new.
- Rationale: Carries out [Double opt-in for marketing consent](#71d65dc1-dd74-47e1-a12c-17a66a4015cb), [Advertising email only with consent](#d824b78c-7080-44b6-b1a4-33477f4fd03d) and [Conditions for consent](#df4978a5-ec35-4d79-9d75-416002584040); the email follows [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe). 7 days leave time
  to find the email and keep a forgotten link from being opened by a later holder of the address. Whether a minor may
  consent is open (see Open issues); this states only what holds under every candidate.

## Record the proof of each marketing consent

- ID: 1e2f5010-dedc-4990-9014-79d83da89d18
- Statement: When a [marketing consent](#term:marketing%20consent) is recorded or withdrawn, the shop MUST record the email address, the
  date and time in Europe/Berlin, the box text as shown, the place ([checkout](../ordering/ordering.md#term:checkout), account or newsletter form) and the times
  the confirmation was sent and opened, keep the record for 3 years after the consent ends, then delete it. When an
  item is missing, the shop MUST treat the consent as not given and send no advertising email on it.
- Rationale: Carries out [Conditions for consent](#df4978a5-ec35-4d79-9d75-416002584040) (demonstrating [consent](#term:consent)) and [Double opt-in for marketing consent](#71d65dc1-dd74-47e1-a12c-17a66a4015cb). 3 years is the regular limitation
  period of German law[^bgb195] for a recipient's claim about an advertising email; after it the record has no purpose
  ([Data minimisation and storage limitation](#732bc560-91aa-408d-ad19-7565d64e9fd8)).

## Withdraw marketing consent in one step

- ID: 8f1240f9-de9b-4dd2-958f-f99d43aff078
- Statement: Every advertising email MUST carry a link that withdraws the [marketing consent](#term:marketing%20consent) of its address
  without login or further input, and the [account](#term:account) settings MUST offer the same; the shop MUST end the consent
  when the link is opened or the setting saved and send that address no advertising email from then on. A link that
  matches no consent MUST open a form that takes an email address and ends its consent.
- Rationale: Carries out [Conditions for consent](#df4978a5-ec35-4d79-9d75-416002584040) (withdrawing as easy as giving [consent](#term:consent)) and [Advertising by email](#39360890-fcde-4cf9-a034-84c4b55907a3) (objecting at any
  time); the withdrawal is recorded as [Record the proof of each marketing consent](#1e2f5010-dedc-4990-9014-79d83da89d18) requires.

# Open issues

- [Retention of records after erasure](#b9e9e9c2-e42f-44ba-9068-40aad9396b90) keeps [invoices](../payments/payments.md#term:invoice) and their supporting records for 10 years and its policy says it covers AO § 147; since
  2025 AO § 147 Abs. 3 sets 8 years for accounting vouchers (Abs. 1 Nr. 4), invoices among them.[^ao147] Without an
  obligation for years 9 and 10, [Right to erasure and its limits](#b31b40be-7533-4770-9802-7c128290947e) would not exempt those [retained records](#term:retained%20record) from
  [erasure](#term:erasure). The candidates: 8 years for invoices and their records, or 10 years with a named obligation or legal
  claim. Affects: [Retention of records after erasure](#b9e9e9c2-e42f-44ba-9068-40aad9396b90), [Right to erasure and its limits](#b31b40be-7533-4770-9802-7c128290947e), [Erasure on request does not wait for open orders](#fa92445f-3da9-42f9-b828-97f1195c057d)
- Whether a person under 16, or under 18, may register an [account](#term:account) or give a [marketing consent](#term:marketing%20consent) is not
  decided; Regulation (EU) 2016/679, Article 8(1) requires parental [consent](#term:consent) for a child under 16.[^gdpr] The
  candidates: both only for persons declaring they are 18 or older, or from 16 with orders limited by the law on
  minors. Affects: [Conditions for consent](#df4978a5-ec35-4d79-9d75-416002584040), [Confirm marketing consent by double opt-in](#1f58a2ca-0143-48d1-81e8-5d8ee175ea3d)
- How a person who lost the mailbox of an [account](#term:account) proves who they are is not decided: [Checking who makes a request](#e2d04580-276d-45d2-adc4-5a1788bd761d) and [Login with email address and password](#a5b68cfb-c666-4e1c-b0ef-89d49302b738)
  rely on that mailbox. The candidates: a [support agent](../project.md#term:staff) asks for the number and invoice address of one
  of the account's orders, then lets the person verify a new address; or an identity document copy deleted after the
  check. Affects: [Checking who makes a request](#e2d04580-276d-45d2-adc4-5a1788bd761d), [Login with email address and password](#a5b68cfb-c666-4e1c-b0ef-89d49302b738), [One verified email address per account](#f309d3b6-73f2-456e-907d-385e0b24dcec)
- No document says how the shop detects a breach of [personal data](#term:personal%20data), notifies the supervisory authority within
  72 hours and informs affected [customers](../project.md#term:customer) and [guests](../project.md#term:guest) (Regulation (EU) 2016/679,
  Articles 33 and 34).[^gdpr] Affects: none

[^gdpr]: Regulation (EU) 2016/679, General Data Protection Regulation https://eur-lex.europa.eu/eli/reg/2016/679/oj
[^eprivacy]: Directive 2002/58/EC on privacy and electronic communications https://eur-lex.europa.eu/eli/dir/2002/58/oj
[^uwg7]: Gesetz gegen den unlauteren Wettbewerb (UWG) § 7, Unzumutbare Belästigungen https://www.gesetze-im-internet.de/uwg_2004/__7.html
[^reg1182]: Regulation (EEC, Euratom) No 1182/71 determining the rules applicable to periods, dates and time limits https://eur-lex.europa.eu/eli/reg/1971/1182/oj
[^ao147]: Abgabenordnung (AO) § 147, Ordnungsvorschriften für die Aufbewahrung von Unterlagen https://www.gesetze-im-internet.de/ao_1977/__147.html
[^bgb195]: Bürgerliches Gesetzbuch (BGB) § 195, Regelmäßige Verjährungsfrist https://www.gesetze-im-internet.de/bgb/__195.html
[^accountpolicy]: Nordlys Home account policy https://example.com/shop/policy/accounts.md
[^retentionpolicy]: Nordlys Home data retention policy https://example.com/shop/policy/data-retention.md
