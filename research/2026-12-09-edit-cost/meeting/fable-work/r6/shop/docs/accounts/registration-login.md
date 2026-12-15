---
type: Feature
title: Registration and login
description: How a consumer registers an account and verifies its email address, how a customer logs in and resets a forgotten password, and how a guest opens a guest order without an account.
sources:
  - id: gdpr
    resource: https://eur-lex.europa.eu/eli/reg/2016/679/oj
    title: Regulation (EU) 2016/679, General Data Protection Regulation
  - id: eprivacy
    resource: https://eur-lex.europa.eu/eli/dir/2002/58/oj
    title: Directive 2002/58/EC on privacy and electronic communications
  - id: dir2009136
    resource: https://eur-lex.europa.eu/eli/dir/2009/136/oj
    title: Directive 2009/136/EC amending Directive 2002/58/EC, among others
status: draft
---

# Purpose

A [customer](../project.md#term:customer) needs an [account](accounts.md#term:account) that only they can use; a [guest](../project.md#term:guest) needs to follow an [order](../ordering/ordering.md#term:order) without one. This feature
specifies registration and the verification of the email address, passwords and how the shop keeps them, login and the
[login session](#term:login%20session), the limit on failed logins, password reset, and the [guest order link](#term:guest%20order%20link). It applies [One verified email address per account](accounts.md#f309d3b6-73f2-456e-907d-385e0b24dcec), [Login with email address and password](accounts.md#a5b68cfb-c666-4e1c-b0ef-89d49302b738) and [Guest orders stay apart from accounts](accounts.md#cab00cd9-9cdc-4fa4-a9ed-9b15b0dee847), and
sets the password length, the password storage and the limit on failed logins that the accounts domain leaves to it.

Not in scope: what guest checkout asks for and how carts merge at login (checkout feature); changing the email address,
correcting or erasing account data and the erasure of [inactive accounts](accounts.md#term:inactive%20account) (personal data feature); [marketing consent](accounts.md#term:marketing%20consent) (accounts domain); a
person who lost the mailbox of an account (accounts domain, Open issues).

# Terms

- **verification link**: the link the shop emails to the address given at the registration of an [account](accounts.md#term:account); opened
  while valid, it makes that address the account's [verified email address](accounts.md#term:verified%20email%20address). [Send a verification link](#4f7c01a8-1ab6-4704-8ca1-bfdf3d2a9457) sets its validity.
- **password reset link**: a link the shop emails on request to the [verified email address](accounts.md#term:verified%20email%20address) of an [account](accounts.md#term:account), with which its opener sets a
  new password; [Send a password reset link](#5b3d9a7a-98e9-462e-a69a-6606ea50d489) sets its validity.
- **login session**: the state in which one browser is logged in to an [account](accounts.md#term:account) after a successful login, until
  [Log in with email address and password](#cf8ed9ef-35b9-4783-8b6e-4a2324fbd531) or [Set a new password through a reset link](#81664d45-a6d1-4fe9-b50b-57dbcc030c6e) ends it.
- **guest order link**: a link unique to one [order](../ordering/ordering.md#term:order) of a [guest](../project.md#term:guest) that opens that order without a login.

# Rules

## Security of processing

- ID: 4a1a1001-f7bf-4d8f-998e-bad131e4b0c7
- Statement: The controller implements technical and organisational measures that ensure a level of security
  appropriate to the risk, taking into account the state of the art, the costs of implementation and the nature, scope,
  context and purposes of processing, including as appropriate the encryption of [personal data](accounts.md#term:personal%20data) and the ability to ensure the
  ongoing confidentiality and integrity of processing systems. The risks weighed include unauthorised disclosure of, or
  access to, personal data.
- Rationale: The controller "should evaluate the risks inherent in the processing and implement measures to mitigate
  those risks, such as encryption".[^gdpr]
- Source: Regulation (EU) 2016/679, Article 32(1)(a) and (b) and 32(2), recital 83[^gdpr]

## Storing information on the consumer's device

- ID: a1eef644-02d7-4e97-b41e-77102cce682b
- Statement: Storing information, or gaining access to information already stored, in the terminal equipment of a user
  is allowed only with the user's [consent](accounts.md#term:consent), given with clear and comprehensive information, unless it is strictly
  necessary for the provider of a service the user explicitly requested to provide that service.
- Source: Directive 2002/58/EC, Article 5(3)[^eprivacy], as amended by Directive 2009/136/EC, Article 2(5)[^dir2009136]

# Decisions

## Unverified accounts give way

- ID: f921c2ea-9739-46c6-aea0-c54a2aa086c9
- Statement: An [account](accounts.md#term:account) whose address is not yet a [verified email address](accounts.md#term:verified%20email%20address) cannot be logged in to and holds no claim on its address:
  it is deleted when its [verification link](#term:verification%20link) expires unopened, and a new registration with the same address replaces it.
- Rationale: Until the link is opened nobody has shown control of the mailbox, so the account may come from a mistyped
  or a false address. Keeping it would hold [personal data](accounts.md#term:personal%20data) nobody confirmed, against [Data minimisation and storage limitation](accounts.md#732bc560-91aa-408d-ad19-7565d64e9fd8), and would bar the holder of the
  address under [One verified email address per account](accounts.md#f309d3b6-73f2-456e-907d-385e0b24dcec).
- Alternatives: Login before verification with ordering blocked: the account could gather saved addresses for a
  mailbox its user does not control; rejected. Keeping unverified accounts until they become [inactive accounts](accounts.md#term:inactive%20account): the holder of a
  mistyped address could not register for 3 years; rejected.
- Consequences: A person who registers twice before opening the first link has to open the second.

## Passwords of 10 characters or more, without composition rules

- ID: 39f767e5-bdbc-4423-b0b8-d4d01087a3c7
- Statement: A password has 10 to 128 characters of any kind, spaces included. The shop sets no rule on character
  classes and never asks a [customer](../project.md#term:customer) to change a password at intervals.
- Rationale: Length decides how long guessing takes once hashes leak ([Security of processing](#4a1a1001-f7bf-4d8f-998e-bad131e4b0c7)); composition
  rules and forced changes lead to patterns such as "Sommer2027!" and to passwords written down. 128 characters bound
  the work of hashing one login.
- Alternatives: 8 characters with an upper-case letter, a digit and a symbol: guessed faster and harder to remember;
  rejected. A change every 12 months: customers who log in a few times a year would mostly reset; rejected. No upper
  limit: very long passwords could tie up the login; rejected.

## Five failed logins lock the login for 15 minutes

- ID: 00510b9b-8366-45e2-9ca6-3a83825d53b0
- Statement: After 5 failed logins in a row with one email address, the shop refuses every login with that address for
  15 minutes, whether or not an [account](accounts.md#term:account) has it; a password reset stays possible.
- Rationale: Carries out [Security of processing](#4a1a1001-f7bf-4d8f-998e-bad131e4b0c7) against guessing: 5 attempts leave room for typing errors,
  and 15 minutes cut guessing to 480 attempts a day. Counting by address gives every address the same answer, as
  [The same answer whether or not an address has an account](#b41707d4-8dbd-409a-950d-f339d769b027) requires.
- Alternatives: A lock until the password is reset: anyone who knows a [customer](../project.md#term:customer)'s address could lock the account at
  will; rejected. A CAPTCHA: a third party sees every login, and it bars consumers with impaired sight; rejected. A
  limit per IP address: attackers change addresses, and households and mobile networks share them; rejected.
- Consequences: A person who knows a customer's address can delay that customer's login by 15 minutes at a time.

## The same answer whether or not an address has an account

- ID: b41707d4-8dbd-409a-950d-f339d769b027
- Statement: Registration, password reset and a failed login show the same message for an email address that belongs
  to an [account](accounts.md#term:account) as for one that does not; only what the shop emails to that address differs.
- Rationale: Whether a person has an account with the shop is [personal data](accounts.md#term:personal%20data); a page that tells it lets anyone who knows an
  address learn it, and lets attackers sort addresses before guessing passwords ([Security of processing](#4a1a1001-f7bf-4d8f-998e-bad131e4b0c7)). The
  holder of the mailbox learns it by email.
- Alternatives: "This address is already registered" at registration: common, but tells anyone; rejected. A distinct
  message at password reset only: tells it the same way; rejected.
- Consequences: A [customer](../project.md#term:customer) who registers again by mistake learns from an email, not from the page, that the account
  exists.

## Guest orders opened by a link in their emails

- ID: 6344ee39-a97c-41a6-8fdc-2311f2f076d1
- Statement: A [guest](../project.md#term:guest) opens a guest [order](../ordering/ordering.md#term:order) through a [guest order link](#term:guest%20order%20link) in the emails about that order; no password, code or
  account is asked for.
- Rationale: The shop knows a guest only by the email address given with the order, and [Guest orders stay apart from accounts](accounts.md#cab00cd9-9cdc-4fa4-a9ed-9b15b0dee847) gives a guest no
  account; the mailbox is also what [Checking who makes a request](accounts.md#e2d04580-276d-45d2-adc4-5a1788bd761d) relies on.
- Alternatives: Order number and email address typed into a form: neither is a secret, and whoever saw the guest's
  [invoice](../payments/payments.md#term:invoice) has both; rejected. A code emailed for each visit: every visit waits for an email; rejected. Only through a
  [support agent](../project.md#term:staff): a guest could not follow the order alone; rejected.
- Consequences: Whoever the guest forwards such an email to can open the order.

# Use cases

## Open an account

- Actor: [customer](../project.md#term:customer)

1. The consumer enters an email address, a name and a password in the registration form.
2. The shop checks the entries and creates an account whose address is not yet verified
   ([Register an account](#5c20d5ea-ef38-48c4-bada-29d5ff68b792), [Check a new password](#b8c9a91c-30d6-4264-8bd1-10cbfb92d662)).
3. The shop emails a verification link to the address and says so ([Send a verification link](#4f7c01a8-1ab6-4704-8ca1-bfdf3d2a9457)).
4. The consumer opens the link.
5. The shop marks the address verified and shows the login form with it filled in
   ([Send a verification link](#4f7c01a8-1ab6-4704-8ca1-bfdf3d2a9457)).
6. The customer logs in ([Log in with email address and password](#cf8ed9ef-35b9-4783-8b6e-4a2324fbd531)).

Extensions:

- 2a. The password is too short: the shop marks the field and keeps the other entries
  ([Check a new password](#b8c9a91c-30d6-4264-8bd1-10cbfb92d662)); resume at 1.
  - Example: "lampe2027" has 9 characters and is refused; "lampe nordlys 2027" has 18 and is accepted.
- 2b. The address belongs to an account with a verified email address: the shop shows the page of step 3 and emails
  the address a notice ([Answer a registration for a registered address](#dc4b7d1a-f854-4ffa-b106-c72f43fef22f)); the use case ends.
- 4a. The link is not opened in time: the shop deletes the account ([Delete an account not verified in time](#93ceee5b-33c2-4edf-8c51-001a540681df));
  the use case ends.
  - Example: registered on Monday 1 March 2027 at 18:40, the link works until 8 March 2027, 24:00 Berlin time.

## Reset a forgotten password

- Actor: [customer](../project.md#term:customer)

1. The customer enters the email address and a wrong password.
2. The shop refuses the login without saying which entry is wrong ([Log in with email address and password](#cf8ed9ef-35b9-4783-8b6e-4a2324fbd531)).
3. The customer asks for a password reset with the address.
4. The shop shows the same confirmation for every address and emails a password reset link to the account's address
   ([Send a password reset link](#5b3d9a7a-98e9-462e-a69a-6606ea50d489)).
5. The customer opens the link and sets a new password.
6. The shop stores the new password, ends every login session of the account and shows the login form
   ([Set a new password through a reset link](#81664d45-a6d1-4fe9-b50b-57dbcc030c6e), [Keep passwords only as a salted hash](#08334fa8-df15-477c-b870-149f31201b9c)).
7. The shop emails the customer that the password was changed ([Tell the customer of a changed password](#63f34855-c417-4af9-9d56-3e3ae4108336)).
8. The customer logs in with the new password ([Log in with email address and password](#cf8ed9ef-35b9-4783-8b6e-4a2324fbd531)).

Extensions:

- 2a. The login is the fifth failure in a row: the shop refuses logins with the address for 15 minutes
  ([Lock logins after 5 failures in a row](#d8fbcb8c-b247-4762-98f0-f58f68a3859c)); resume at 3.
  - Example: the fifth failure at 20:05 locks logins until 20:20; a new password set at 20:10 ends the lock.
- 5a. The link is opened after 60 minutes or a second time: the shop shows that it no longer works and offers a new
  one ([Set a new password through a reset link](#81664d45-a6d1-4fe9-b50b-57dbcc030c6e)); resume at 3.

## Follow a guest order

- Actor: [guest](../project.md#term:guest)

1. The guest places an order through the use case Check out as a guest of [Checkout](../ordering/checkout.md).
2. The shop emails the order confirmation with a guest order link ([Give a guest a link to the guest order](#dc4331f1-7b3f-4333-b002-be976d9a69fc)).
3. The guest opens the link.
4. The shop shows the order and its state without a login ([Give a guest a link to the guest order](#dc4331f1-7b3f-4333-b002-be976d9a69fc)).

Extensions:

- 4a. The order is closed, or was cancelled more than 30 days ago: the shop shows that the link no longer opens it and how to reach a support
  agent ([Give a guest a link to the guest order](#dc4331f1-7b3f-4333-b002-be976d9a69fc)); the use case ends.

# Requirements

## Register an account

- ID: 5c20d5ea-ef38-48c4-bada-29d5ff68b792
- Statement: When a consumer submits the registration form, the shop MUST require an email address, a name and a
  password, check the address as [Check the email address and the address fields](../ordering/checkout.md#c8964e4e-8f00-4c80-9fbe-6e79a90852b8) checks a [guest](../project.md#term:guest)'s and the password as [Check a new password](#b8c9a91c-30d6-4264-8bd1-10cbfb92d662)
  requires, and then create an [account](accounts.md#term:account) whose address is not yet verified, replacing an unverified account with the same
  address, compared without letter case. It MUST NOT require a postal address, a telephone number or a means of
  payment, and MUST attach no guest [order](../ordering/ordering.md#term:order) to the account. When a check fails, it MUST mark each failing field, keep
  every entry but the password and create no account. An address of an account with a [verified email address](accounts.md#term:verified%20email%20address) is excluded;
  [Answer a registration for a registered address](#dc4b7d1a-f854-4ffa-b106-c72f43fef22f) covers it.
- Rationale: Carries out [One verified email address per account](accounts.md#f309d3b6-73f2-456e-907d-385e0b24dcec), [Unverified accounts give way](#f921c2ea-9739-46c6-aea0-c54a2aa086c9) and [Guest orders stay apart from accounts](accounts.md#cab00cd9-9cdc-4fa4-a9ed-9b15b0dee847); an account needs no postal
  address or telephone number ([Data minimisation and storage limitation](accounts.md#732bc560-91aa-408d-ad19-7565d64e9fd8)). The box for advertising email follows [Confirm marketing consent by double opt-in](accounts.md#1f58a2ca-0143-48d1-81e8-5d8ee175ea3d). Whether registration asks
  for a declaration of age is open in the accounts domain; this requirement states only what holds under every
  candidate.

## Send a verification link

- ID: 4f7c01a8-1ab6-4704-8ca1-bfdf3d2a9457
- Statement: When an [account](accounts.md#term:account) is created, the shop MUST email a [verification link](#term:verification%20link) to its address, valid for one use until the end
  of the 7th day after sending as [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) and [Move a period's end off a non-working day](../project.md#6a8c0895-f88b-405f-897c-349f5296a5ab) count it, and show that a link was sent. When the link is
  opened in time, the shop MUST make the address the account's [verified email address](accounts.md#term:verified%20email%20address) and show the login form with the address filled
  in, starting no [login session](#term:login%20session). An expired, used or replaced link MUST show that it no longer works and change nothing; an
  email that cannot be delivered MUST leave the account unverified.
- Rationale: Carries out [One verified email address per account](accounts.md#f309d3b6-73f2-456e-907d-385e0b24dcec) and [Unverified accounts give way](#f921c2ea-9739-46c6-aea0-c54a2aa086c9); the email follows [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe), and with
  no [order](../ordering/ordering.md#term:order) to list, a failed one goes to no [support agent](../project.md#term:staff). 7 days are the period of [Confirm marketing consent by double opt-in](accounts.md#1f58a2ca-0143-48d1-81e8-5d8ee175ea3d), so both links a new [customer](../project.md#term:customer)
  may receive expire alike. No session starts, because only a login counts as use ([Erasure of inactive accounts](accounts.md#02673ca8-a0e7-4981-bad0-25a6319591af)).

## Answer a registration for a registered address

- ID: dc4b7d1a-f854-4ffa-b106-c72f43fef22f
- Statement: When a consumer registers with the address of an [account](accounts.md#term:account) that has a [verified email address](accounts.md#term:verified%20email%20address), the shop MUST show the page
  that [Send a verification link](#4f7c01a8-1ab6-4704-8ca1-bfdf3d2a9457) shows, create no account, leave the existing one unchanged and email the
  address a notice that someone tried to register with it, with a link to the login form and a link to request a [password reset link](#term:password%20reset%20link).
- Rationale: Carries out [The same answer whether or not an address has an account](#b41707d4-8dbd-409a-950d-f339d769b027) and [One verified email address per account](accounts.md#f309d3b6-73f2-456e-907d-385e0b24dcec); the notice
  follows [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe).

## Delete an account not verified in time

- ID: 93ceee5b-33c2-4edf-8c51-001a540681df
- Statement: When the [verification link](#term:verification%20link) of an [account](accounts.md#term:account) expires unopened, the shop MUST delete the account with its name and
  password hash at once, keep nothing of it and send no email about it.
- Rationale: Carries out [Unverified accounts give way](#f921c2ea-9739-46c6-aea0-c54a2aa086c9). An unverified account cannot place an [order](../ordering/ordering.md#term:order), so no
  [retained record](accounts.md#term:retained%20record) belongs to it, and an email would go to an address whose holder may never have registered.

## Log in with email address and password

- ID: cf8ed9ef-35b9-4783-8b6e-4a2324fbd531
- Statement: When a consumer submits an email address and a password that match an [account](accounts.md#term:account) with a [verified email address](accounts.md#term:verified%20email%20address), the
  address compared without letter case, the shop MUST start a [login session](#term:login%20session) in that browser, record the date and time of the
  login in Europe/Berlin with the account, and merge the [browser cart](../ordering/checkout.md#term:browser%20cart) as [Merge the browser cart at login](../ordering/checkout.md#c8566076-acf4-4df0-96af-14f1efaf1244) requires. The session MUST end at logout
  and at the end of the 30th day after the login, counted as [Count periods in days from the day after the event](../project.md#8265b442-b413-4dbc-8080-b50c5803c6e5) and [Move a period's end off a non-working day](../project.md#6a8c0895-f88b-405f-897c-349f5296a5ab) count it, also while in use. When
  the entries match no such account, the shop MUST show "Email address or password is wrong" and start no session;
  when they match an unverified account, it MUST say that the address is first to be confirmed through the link sent
  to it. Logins during a lock are excluded; [Lock logins after 5 failures in a row](#d8fbcb8c-b247-4762-98f0-f58f68a3859c) covers them.
- Rationale: Carries out [Login with email address and password](accounts.md#a5b68cfb-c666-4e1c-b0ef-89d49302b738), [Unverified accounts give way](#f921c2ea-9739-46c6-aea0-c54a2aa086c9) and
  [The same answer whether or not an address has an account](#b41707d4-8dbd-409a-950d-f339d769b027). [Inactivity counted from the last login](accounts.md#4f2e7f01-eee9-4e78-8be5-4954c32c7efa) counts the recorded logins, and only
  a login counts as use ([Erasure of inactive accounts](accounts.md#02673ca8-a0e7-4981-bad0-25a6319591af)): a session that ends after 30 days even in use makes a [customer](../project.md#term:customer) who shops often log in
  often, and limits a session left on a shared computer. The session cookie is strictly necessary for the login asked
  for and needs no [consent](accounts.md#term:consent) ([Storing information on the consumer's device](#a1eef644-02d7-4e97-b41e-77102cce682b)).

## Lock logins after 5 failures in a row

- ID: d8fbcb8c-b247-4762-98f0-f58f68a3859c
- Statement: When the fifth login in a row with one email address fails, the shop MUST refuse every login with that
  address for 15 minutes from that failure, also with the right password and whether or not an [account](accounts.md#term:account) has the
  address, and MUST show the time at which logins are possible again and a link to request a [password reset link](#term:password%20reset%20link). A successful
  login, or a password set through [Set a new password through a reset link](#81664d45-a6d1-4fe9-b50b-57dbcc030c6e), MUST set the count back to
  zero and end the lock.
- Rationale: Carries out [Five failed logins lock the login for 15 minutes](#00510b9b-8366-45e2-9ca6-3a83825d53b0) and
  [The same answer whether or not an address has an account](#b41707d4-8dbd-409a-950d-f339d769b027); a period in minutes runs from its moment
  ([Berlin time and one count for every period](../project.md#5cbc7073-86b8-447f-88b3-9475e8a1f448)).

## Keep passwords only as a salted hash

- ID: 08334fa8-df15-477c-b870-149f31201b9c
- Statement: When a password is set, the shop MUST store only a hash of it made with a memory-hard password hashing
  function and a salt of its own, MUST NOT store, log, email or show the password itself, and MUST give no member of
  [staff](../project.md#term:staff) a means to read a password or to set one for a [customer](../project.md#term:customer). When the hash cannot be made, the shop MUST keep the
  previous password of the [account](accounts.md#term:account), if any, and report the failure on the form.
- Rationale: Carries out [Security of processing](#4a1a1001-f7bf-4d8f-998e-bad131e4b0c7): a stolen database then yields no password, which customers
  often reuse elsewhere, and a memory-hard function with a salt per password is the state of the art against guessing
  from hashes.

## Check a new password

- ID: b8c9a91c-30d6-4264-8bd1-10cbfb92d662
- Statement: When a consumer sets a password, at registration or through a [password reset link](#term:password%20reset%20link), the shop MUST refuse it if it has
  fewer than 10 or more than 128 characters or equals the email address of the [account](accounts.md#term:account), mark the field with the reason
  and keep the password unchanged; it MUST NOT require characters of particular classes.
- Rationale: Carries out [Passwords of 10 characters or more, without composition rules](#39f767e5-bdbc-4423-b0b8-d4d01087a3c7); the email address is
  refused because others know it. Whether passwords known from breaches are refused too is open (see Open issues);
  this requirement states only what holds under every candidate.

## Send a password reset link

- ID: 5b3d9a7a-98e9-462e-a69a-6606ea50d489
- Statement: When someone requests a password reset for an email address, the shop MUST show "If an account has this
  address, we have sent a link to it", and, when the address is the [verified email address](accounts.md#term:verified%20email%20address) of an [account](accounts.md#term:account), MUST email it a [password reset link](#term:password%20reset%20link)
  valid for one use for 60 minutes from sending, which makes the account's earlier links invalid. For any other address
  it MUST send nothing.
- Rationale: Carries out [Login with email address and password](accounts.md#a5b68cfb-c666-4e1c-b0ef-89d49302b738) and [The same answer whether or not an address has an account](#b41707d4-8dbd-409a-950d-f339d769b027); the email
  follows [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe). 60 minutes cover a delayed email and keep a link left in a mailbox from serving later; a period in
  minutes runs from its moment ([Berlin time and one count for every period](../project.md#5cbc7073-86b8-447f-88b3-9475e8a1f448)). A person who lost the mailbox is not served; the accounts domain lists that
  as open.

## Set a new password through a reset link

- ID: 81664d45-a6d1-4fe9-b50b-57dbcc030c6e
- Statement: When a [password reset link](#term:password%20reset%20link) is opened unused within its 60 minutes, the shop MUST let the opener set a new password,
  checked as [Check a new password](#b8c9a91c-30d6-4264-8bd1-10cbfb92d662) requires; once it is set, the shop MUST mark the link used, end every
  [login session](#term:login%20session) of the [account](accounts.md#term:account) and show the login form. An expired or used link MUST show that it no longer works, offer a
  new one and change nothing.
- Rationale: Carries out [Login with email address and password](accounts.md#a5b68cfb-c666-4e1c-b0ef-89d49302b738) and [Security of processing](#4a1a1001-f7bf-4d8f-998e-bad131e4b0c7): ending every session shuts out whoever used the
  old password. The [customer](../project.md#term:customer) logs in afterwards because only a login counts as use ([Erasure of inactive accounts](accounts.md#02673ca8-a0e7-4981-bad0-25a6319591af)).

## Tell the customer of a changed password

- ID: 63f34855-c417-4af9-9d56-3e3ae4108336
- Statement: When a password is set through [Set a new password through a reset link](#81664d45-a6d1-4fe9-b50b-57dbcc030c6e), the shop MUST email
  the [verified email address](accounts.md#term:verified%20email%20address) of the [account](accounts.md#term:account) that the password was changed, with the date and time in Europe/Berlin and a link to
  request a [password reset link](#term:password%20reset%20link); when the email cannot be delivered, the shop MUST record the failure with the account.
- Rationale: Carries out [Security of processing](#4a1a1001-f7bf-4d8f-998e-bad131e4b0c7): a [customer](../project.md#term:customer) who did not make the change learns of it while
  the mailbox is still theirs. The email follows [Send consumer messages by email](../project.md#eb9af74c-f421-4283-b988-6ee6ec88c3fe), whose listing for a [support agent](../project.md#term:staff) concerns [orders](../ordering/ordering.md#term:order).

## Give a guest a link to the guest order

- ID: dc4331f1-7b3f-4333-b002-be976d9a69fc
- Statement: When the shop sends a [guest](../project.md#term:guest) the order confirmation of [Send the order confirmation](../ordering/checkout.md#b12458f0-1565-4962-859e-5e52acd92c84), it MUST
  include a [guest order link](#term:guest%20order%20link) holding a random value of at least 128 bits that opens, without a login, that [order](../ordering/ordering.md#term:order) alone: its
  items, amounts, state and addresses. The link MUST open the order until it is closed or, for a cancelled order, until 30 days after its cancellation, and afterwards
  MUST show that it no longer does and how to reach a [support agent](../project.md#term:staff).
- Rationale: Carries out [Guest orders opened by a link in their emails](#6344ee39-a97c-41a6-8fdc-2311f2f076d1); 128 random bits cannot be guessed
  ([Security of processing](#4a1a1001-f7bf-4d8f-998e-bad131e4b0c7)). An order is closed 14 days after its returns period
  ([Delivered orders closed 14 days after the returns period](../ordering/ordering.md#9ae7644a-bdb4-4672-a151-fdeed7806533)), so the link serves for the whole time the
  guest may act on the order. The period after a cancellation follows [Send the order link with a guest's order confirmation](../ordering/order-changes.md#f5b9b55f-80f7-45d4-b4ca-cb858321ecf8).

# Open issues

- Whether a new password is also refused when it is on a list of passwords known from breaches is not decided. The
  candidates: a list the shop keeps and updates, a query to an outside service that receives only the first 5
  characters of the password's hash, or no such check. Affects:
  [Passwords of 10 characters or more, without composition rules](#39f767e5-bdbc-4423-b0b8-d4d01087a3c7), [Check a new password](#b8c9a91c-30d6-4264-8bd1-10cbfb92d662)
- How a [guest](../project.md#term:guest) who lost the emails of an [order](../ordering/ordering.md#term:order) gets a new [guest order link](#term:guest%20order%20link) is not decided. The candidates: a form that takes
  the order number and the email address and sends a new link to the order's address, with the same answer whether or
  not they match; or a [support agent](../project.md#term:staff) sends one after the check of [Checking who makes a request](accounts.md#e2d04580-276d-45d2-adc4-5a1788bd761d). Affects:
  [Guest orders opened by a link in their emails](#6344ee39-a97c-41a6-8fdc-2311f2f076d1), [Give a guest a link to the guest order](#dc4331f1-7b3f-4333-b002-be976d9a69fc)

[^gdpr]: Regulation (EU) 2016/679, General Data Protection Regulation https://eur-lex.europa.eu/eli/reg/2016/679/oj
[^eprivacy]: Directive 2002/58/EC on privacy and electronic communications https://eur-lex.europa.eu/eli/dir/2002/58/oj
[^dir2009136]: Directive 2009/136/EC amending Directive 2002/58/EC, among others https://eur-lex.europa.eu/eli/dir/2009/136/oj
