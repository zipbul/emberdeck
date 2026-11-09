# Design

## Context

See proposal.md - Why. The rules relied on are Directive 2011/83/EU Articles 9, 11, 13, 14 and 16, Article 11a as
inserted by Directive (EU) 2023/2673, and Regulation (EEC, Euratom) No 1182/71 Article 3 for counting days (recital 41
of the Directive). Three dates drive the deadlines: when the statement was sent (in time or not), when the shop
received it (refund deadline), and when the goods or proof of sending arrived (end of withholding). What the customer
was told before buying decides who pays the return and whether deductions are allowed (Art. 6(1)(h) and (i), Art. 14),
so each order keeps a record of the pre-contract notices it showed.

## Goals / Non-Goals

**Goals:** deadlines computed from recorded dates, not judged by staff; one withdrawal's full history visible to any
agent.

**Non-Goals:** choosing carriers, payment providers or systems; collecting goods; national rules beyond holidays.

## Decisions

**1. Withdrawal and refund are separate records.** A withdrawal holds items and quantities, channel, the three dates
above, period end, return option, arrival date, and per-item grade, deduction and photos; it moves submitted →
awaiting goods → sent → received → inspected → closed. A refund holds its amount breakdown, deadline, means and status
(due → paid → confirmed, or failed). An order can have several of each. Alternative: tracking returns on the order
status; rejected because partial withdrawals need their own dates.

**2. The customer pays return shipping.** The pre-contract notice says so, as Art. 14(1) and Annex I(A) allow, with an
estimated maximum for bulky furniture; a prepaid label at a published price is optional. Alternatives: free returns,
rejected for low-priced kitchenware margins (kept as a switch for campaigns); collecting furniture, rejected because a
trader who offers collection loses the right to withhold the refund (Art. 13(3)).

**3. Partial returns are allowed per item and quantity; delivery is refunded pro rata.** Art. 13(1) reimburses
delivery "if applicable" without saying how for part of an order. Sharing by item price, the last withdrawal taking
the remainder, returns the whole standard delivery to a customer who returns everything over several requests.
Alternatives: refund delivery only on a whole-order withdrawal, rejected because a customer returning most items paid
to ship them; full delivery on every withdrawal, rejected because it pays delivery more than once.

**4. Diminished value uses a published grade schedule:** "as new" (no deduction), "handled" and "used" (fixed
percentages of the item price), "unsellable" (up to the full price). Alternatives: amounts set freely by staff,
rejected as inconsistent and hard to justify to customers; no deductions, rejected because furniture and textiles can
come back used.

**5. The refund is triggered by goods or proof of sending, whichever comes first, and paid after inspection or at the
deadline.** Art. 13(3) allows withholding only until the earlier of the two; Art. 13(1) sets 14 days from receiving
the statement. Inspecting first keeps deductions inside the refund when goods arrive in time; value found later
becomes a claim, never a card charge. Alternatives: pay only on receipt, rejected because it can breach Art. 13(1)
once proof of sending exists; pay on the statement, rejected because it gives up withholding the law allows.

**6. Days are counted in the delivery country:** the carrier's delivery confirmation sets the start, the period ends
at local midnight, and that country's holidays apply. Without a confirmation the function stays open and an agent
sets the date from the customer's evidence.

## Risks / Trade-offs

- [Pro rata delivery interprets "if applicable" in Art. 13(1)] → legal review before launch; the rule sits in one
  requirement.
- [Refunds paid at the deadline before inspection leave deductions to claim back] → prepaid labels shorten transit;
  agents report how often claims arise.
- [Member States may prescribe local wording for "withdraw from contract here"] → legal reviews each language.

## Migration Plan

Orders delivered before launch whose period has not ended get the withdrawal function on launch day.

## Open Questions

- Label price per country and the "handled" and "used" percentages: operations set them before launch.
