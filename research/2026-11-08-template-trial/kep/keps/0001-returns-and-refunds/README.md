# KEP-0001: Returns and Refunds After Consumer Withdrawal

<!-- toc -->
- [Release Signoff Checklist](#release-signoff-checklist)
- [Summary](#summary)
- [Motivation](#motivation)
  - [Goals](#goals)
  - [Non-Goals](#non-goals)
- [Proposal](#proposal)
  - [User Stories (Optional)](#user-stories-optional)
  - [Notes/Constraints/Caveats (Optional)](#notesconstraintscaveats-optional)
  - [Risks and Mitigations](#risks-and-mitigations)
- [Design Details](#design-details)
  - [Feature 1: Return request](#feature-1-return-request)
  - [Feature 2: Refund payment](#feature-2-refund-payment)
  - [Policy decisions](#policy-decisions)
  - [Test Plan](#test-plan)
  - [Graduation Criteria](#graduation-criteria)
  - [Upgrade / Downgrade Strategy](#upgrade--downgrade-strategy)
  - [Version Skew Strategy](#version-skew-strategy)
- [Production Readiness Review Questionnaire](#production-readiness-review-questionnaire)
- [Implementation History](#implementation-history)
- [Drawbacks](#drawbacks)
- [Alternatives](#alternatives)
- [Infrastructure Needed (Optional)](#infrastructure-needed-optional)
<!-- /toc -->

## Release Signoff Checklist

Adapted: conformance tests become per-country legal sign-off; kubernetes.io docs become the shop's withdrawal
information. Items marked with (R) are required before launch in any country.

- [ ] (R) Tracking issue for the target release links to this KEP
- [ ] (R) KEP approvers, including legal counsel, have approved the KEP status as `implementable`
- [ ] (R) Design details are appropriately documented; test plan and graduation criteria are in place
- [ ] (R) Legal sign-off for each destination Member State, including the UNRESOLVED block below
- [ ] (R) Production readiness review completed and approved (operations, payments, warehouse leads)
- [ ] "Implementation History" section is up-to-date for milestone
- [ ] Customer-facing withdrawal information, agent playbook, grading guide and price lists match this KEP

## Summary

Hearth & Loom sells home goods at a distance to EU consumers, so every order carries a 14-day right of withdrawal
under [Directive 2011/83/EU][crd]. **Return request** lets a customer withdraw from all or part of an order through
a "Withdraw from contract here" function, get an email acknowledgement and send the goods back; agents bring
withdrawals made by email, letter or phone into the same flow; warehouse staff receive and inspect the goods.
**Refund payment** pays the customer back through the original payment provider by the legal deadline, itemised.

## Motivation

- Since 19 June 2026, a trader selling through an online interface must offer an online withdrawal function
  (Art. 11a, inserted by [Directive (EU) 2023/2673][amd] Art. 1(3), applied from 19 June 2026 per its Art. 2(1)).
- The refund deadline (14 days from being informed, Art. 13(1)) often ends before the goods arrive, so the shop
  must know exactly when it may withhold payment (Art. 13(3)).
- The customer is liable only for diminished value from excess handling (Art. 14(2)) and nothing else (Art. 14(5)).

### Goals

1. A customer withdraws from a whole order or chosen items online, without giving a reason, and gets an
   acknowledgement on a durable medium (email) without undue delay; other channels enter the same flow.
2. 100% of refunds are paid within the legal deadline; internal target is 2 working days after the trigger.
3. Every refund amount and every deduction can be explained line by line, with evidence.

### Non-Goals

- Exchanges, faulty-goods warranty claims, digital content, business customers, gift cards.
- National rules beyond the Directive (covered by per-country legal sign-off); choosing systems or technology.

## Proposal

A withdrawal and its return form one **return request**, opened by the customer or an agent, covering items of one
order: *Submitted* → *Awaiting goods* → *Sent* (proof of sending) → *Received* → *Inspected* → *Closed*. Each
request produces one **refund**, due at the earliest of *Sent* or *Received*. Open policy choices: D1–D4 below.

### User Stories (Optional)

#### Story 1: Full withdrawal with the shop's label
Ana receives a duvet set on 3 March. On 10 March she selects *Withdraw from contract here*, confirms name, order and
email, and presses *Confirm withdrawal*. The email acknowledgement gives the date and time and her send-back deadline
(24 March). She buys the shop's label; the carrier scans the parcel on 12 March (proof of sending), and on 13 March
she is refunded the price plus standard delivery, minus the label, before the parcel reaches the warehouse.

#### Story 2: Partial withdrawal from an express order
Ben orders tea towels and a teapot with express delivery and withdraws from the teapot only. He gets the teapot's
price after its share of the discount and no delivery cost (D2). Withdrawing from everything would refund the
standard delivery price, not the express price (Art. 13(2)).

#### Story 3: Withdrawal by email
Chloé emails at 23:40 on the last day of her period: "Please cancel order 5512." The agent records the email's sent
time, which is in time (Art. 11(2)), and Chloé gets the same acknowledgement.

#### Story 4: Diminished value
Warehouse staff find a stain on a returned wool throw: grade B, photos, price-list cleaning cost. No proof of sending
came first, so the refund is unpaid. Where counsel allows netting, it is paid next working day minus the deduction,
with photos and a dispute link; elsewhere it is paid in full and the deduction becomes a payment request (D3).

### Notes/Constraints/Caveats (Optional)

Legal baseline, read on EUR-Lex ([original text][crd], [consolidated 2022-05-28][cons], [2023/2673][amd]):

| Rule | Source |
|---|---|
| 14 days to withdraw, no reason, no costs beyond Art. 13(2) and Art. 14 | Art. 9(1) |
| Runs from physical possession by the consumer or a third party they name (not the carrier); split deliveries: last good; goods in lots or pieces: last lot or piece | Art. 9(2)(b) |
| Withdrawal information not given: period extends by up to 12 months | Art. 10 |
| Model form (Annex I(B)) or any unequivocal statement; sending before expiry suffices; burden of proof on consumer | Art. 11(1), (2), (4) |
| Online function labelled "withdraw from contract here", available all period; statement with name, contract, electronic address; "confirm withdrawal"; acknowledgement on durable medium with content, date and time | Art. 11a |
| Refund all payments incl. delivery, without undue delay, at most 14 days from being informed; same means of payment unless expressly agreed, no fees | Art. 13(1) |
| Extra cost of a delivery type above the cheapest standard one is not refunded | Art. 13(2) |
| Unless the trader offered to collect, it may withhold until goods received or proof of sending, whichever is earliest | Art. 13(3) |
| Consumer sends goods within 14 days of withdrawing; bears only the direct return cost, unless the trader agreed to bear it or did not inform | Art. 14(1), 6(1)(i), 6(6) |
| Liable only for diminished value from handling beyond establishing nature, characteristics, functioning; never if withdrawal information was missing | Art. 14(2) |
| No withdrawal right for goods made to specification or clearly personalised | Art. 16(c) |

- A directive binds Member States; customers' rights come from national transposing law, hence per-country sign-off.
- Commission [guidance][guid] (not binding): partial withdrawal needs the trader's agreement (5.5.1); "direct cost"
  excludes handling or restocking fees (5.5.2); proof of sending is a carrier's written statement naming sender and
  recipient (5.5.3); diminished value may cover cleaning, repair and lost as-new value, but its enforcement,
  including deduction from the refund, is national law (5.5.4); so is transit risk (5.5.5).
- Recital 44: returning the goods *with a clear statement* is a withdrawal; a parcel alone is not.

### Risks and Mitigations

- **Refund before goods arrive** (D4): lost or empty parcels. Label contract makes the carrier liable for loss.
- **Wrong possession dates or provider failures:** grace window and agent review (RR-3); day-10 alert (RF-5).
- **Over-deduction**: photos, price lists, second-person approval, dispute path (RR-8, RF-4).
- **Withdrawal of someone else's order**: guests identify with order number plus the order's email.
- Security and privacy review: security lead. UX review: customer service lead and counsel (Art. 11a wording).

## Design Details

### Feature 1: Return request

- **RR-1 Entry points.** *Withdraw from contract here* is on every order page, in order and shipping emails, and in
  the site footer; guests use order number plus email; no app is ever required (Art. 11a(1)).
- **RR-2 Statement.** The customer picks items and quantities, confirms name, order and acknowledgement email, then
  presses *Confirm withdrawal*. A reason is optional. The return method is chosen *after* confirmation, so it never
  delays the statement. Personalised items (Art. 16(c)) show as not withdrawable.
- **RR-3 Period.** Possession = delivery to the customer, or collection from a pickup point (the conservative
  reading of Art. 9(2)(b)); the period runs from the order's last delivered good or piece. The function stays 7
  days past the period; later submissions go to agent review, never automatic rejection. Art. 10 extends as due.
- **RR-4 Acknowledgement.** Emailed at once: statement content, date and time of submission (Art. 11a(4)), items,
  latest send-back date (withdrawal + 14 days, Art. 14(1)), return address.
- **RR-5 Other channels.** Agents record email, letter, phone and model-form withdrawals with the date the customer
  sent them (Art. 11(2)); the same acknowledgement follows. A parcel with a clear note counts as a statement; a
  parcel without one is held and the customer asked.
- **RR-6 Sending back.** With the shop label, the carrier's first scan is proof of sending; otherwise the customer
  uploads a carrier receipt naming sender and recipient. Reminders on day 7 and day 12 if nothing is sent.
- **RR-7 Receipt.** Warehouse staff match each parcel to its request on arrival and inspect within 1 working day.
- **RR-8 Inspection.** Grades per the grading guide. **A**: handled as in a shop (Recital 47), opened packaging
  included; no deduction. **B**: needs cleaning or repair; price-list cost. **C**: cannot be sold as new; price paid
  minus price-list second-hand value. Never for defects or transit damage. B and C need two photos; over EUR 30 a
  second person approves. No deduction if withdrawal information was missing (Art. 14(2)).

### Feature 2: Refund payment

- **RF-1 Amount.** Price paid per withdrawn item after its share of order discounts; plus the cheapest standard
  delivery price when the whole order is now withdrawn (D2); minus a shop label if bought (D1); minus netted
  deductions (D3). Never negative; never more than captured minus earlier refunds.
- **RF-2 Trigger and deadline.** Due at the earliest of proof of sending or receipt (D4); paid within 2 working days
  of it, and never later than 14 days after the shop was informed if the trigger came by then (Art. 13(1), (3)).
- **RF-3 Means of payment.** Same instrument through the same provider: card to card, PayPal to PayPal
  (Art. 13(1)); no vouchers (Recital 46). Several partial refunds per order are allowed.
- **RF-4 Notice.** Email listing items, delivery, label and deductions (grade, reason, photos), with a dispute link.
  Agents may reverse a deduction; the difference is refunded at once.
- **RF-5 Failures.** A refund not accepted by the provider by day 10 after being informed alerts an agent. Another
  method needs the customer's express, recorded agreement and must cost them no fees (Art. 13(1)).

### Policy decisions

- **D1 Return shipping: the customer pays the direct cost**, as allowed when informed before purchase (Art. 14(1),
  6(1)(i)). An optional shop label is sold at carrier cost, deducted from the refund; no handling or restocking
  fee. Items not returnable by post (small furniture) state an estimated maximum return cost before purchase
  (Annex I(A), note 5(b)). No collection offer: offering to collect removes the Art. 13(3) right to withhold.
- **D2 Partial returns: allowed per item and quantity** (agreement per guidance 5.5.1). Standard delivery is refunded
  once the whole order is withdrawn, across one or more requests; partial withdrawals refund no delivery. Delivery
  is never charged afterwards if kept items fall below a free-delivery threshold.
- **D3 Diminished value: graded inspection (RR-8) and price lists**, disclosed per RF-4. Netted off the refund only
  where counsel allows and inspection precedes payment; otherwise a separate payment request, never an automatic
  card charge; claims under EUR 20 are written off.
- **D4 Refund trigger: the earliest of proof of sending or receipt.** A receipt-only rule is not available: Art. 13(3)
  ends the right to withhold at whichever comes first.

<<[UNRESOLVED legal counsel, per Member State]>>
1. May diminished value be deducted from the refund (guidance 5.5.4)? Until confirmed: separate requests only (D3).
2. Is D2's no-delivery-refund rule for partial withdrawals accepted? The Directive does not address it.
3. Is a refund "carried out" on provider acceptance or on receipt of funds? Meanwhile the day-10 alert keeps margin.
<<[/UNRESOLVED]>>

### Test Plan

[ ] I/we understand the owners of the involved components may require updates to existing tests to make this
code solid enough prior to committing the changes necessary to implement this enhancement.

##### Prerequisite testing updates
Measure, per carrier, how often "delivered" and pickup-point "collected" scans are missing or wrong.

##### Unit tests
Adapted to rule tables, one case per row: single and split delivery; multi-piece goods; pickup point; letter sent
day 14, received day 16; full, partial and express refunds; discount spread; label; deduction blocked (Art. 14(2)).

##### Integration tests
Each provider's test environment: repeated partial refunds on card and PayPal; expired card; rejection reaching
the day-10 alert. Label carrier: first scan sets *Sent*.

##### e2e tests
Stories 1–4 on a test shop from order to refund, plus an agent-recorded letter and a parcel without a note.

### Graduation Criteria

#### Alpha
- Employee orders in one country; agents can override every automatic step.

#### Beta
- All EU destinations with legal sign-off; 4 weeks with 100% of refunds on time.

#### GA
- One January returns peak with SLOs met; agent overrides below 5% of requests.

### Upgrade / Downgrade Strategy

Orders placed before launch can use the function while their period runs; requests open at launch stay with agents.

### Version Skew Strategy

Adapted to terms versions: each order follows the return-cost terms shown at its purchase. If those did not say the
customer pays return cost, the customer bears none (Art. 14(1), 6(6)).

## Production Readiness Review Questionnaire

### Feature Enablement and Rollback

- **Enable / disable:** per-country switch owned by operations; no downtime. Disabling never removes the withdrawal
  function (Art. 11a): it falls back to a minimal statement form with *Confirm withdrawal*, handled by agents.
- **Default behaviour change:** yes; order pages and emails show the function and refunds become automatic.
- **Rollback / re-enable:** open requests stay with agents under the same deadlines. e2e runs with switch on and off.

### Rollout, Upgrade and Rollback Planning

Roll back if any refund is predicted to miss its deadline, acknowledgements fail above 1%, or overrides exceed 10%.
Switch-off and switch-on are rehearsed on the test shop before beta. No deprecations.

### Monitoring Requirements

- **In use / customer-visible:** statements per day by channel; acknowledgement email and status on the order page.
- **SLOs:** 100% of refunds by deadline; 99% of acknowledgements within 5 minutes; 95% of parcels inspected within
  1 working day; 95% of refunds within 2 working days of trigger. SLIs: the metrics in `kep.yaml`. Missing: when
  funds reach the customer is not visible to the shop (UNRESOLVED item 3).

### Dependencies

- **Payment providers** execute refunds. Outage: refunds queue; the day-10 alert escalates.
- **Carriers** supply delivery and label scans. Outage: customer-stated dates accepted, with agent review.
- **Email** is the durable medium. Outage: on-screen acknowledgement with download; email resent.

### Scalability

API questions do not apply. Returns peak after December; warehouse staffing must keep inspection within 1 working
day. If it slips, refunds are still paid on receipt, and any deduction follows as a separate request (D3).

### Troubleshooting

- **Order records unavailable:** statements are still accepted and acknowledged, then matched to orders.
- **Provider rejects a refund:** RF-5. **Parcel without a request:** RR-5. **SLOs missed:** check provider
  acceptance times, then warehouse backlog, then carrier scan gaps.

## Implementation History

- 2026-11-08: initial draft, status `provisional`.

## Drawbacks

Refunds on proof of sending usually precede inspection, so most deductions become payment requests that may go
unpaid. Customers bear return shipping, which they would not under a free-returns policy.

## Alternatives

- **Free returns:** simpler, but the shop also pays furniture freight. Rejected for now.
- **Shop collects bulky items:** better service, but loses the Art. 13(3) right to withhold. Rejected.
- **Whole-order withdrawal only:** simpler amounts, worse experience. Rejected.
- **Pro-rata delivery refund on partial returns:** the Directive does not require it. Fallback if counsel rejects D2.
- **Refund only on receipt:** unlawful when proof of sending comes first (Art. 13(3)).

## Infrastructure Needed (Optional)

A prepaid return-label contract per country with carrier liability for loss; a freight quote list for bulky items.

[crd]: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32011L0083
[cons]: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02011L0083-20220528
[amd]: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32023L2673
[guid]: https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:52021XC1229(04)
