# Brief for the writers of the shop bundle

Product: "Nordlys Home", an online shop that sells home goods (furniture, lighting, textiles, kitchenware) to consumers.
It is run by Nordlys Home GmbH from Germany and delivers to consumers in Germany and other EU member states.
Jurisdiction: European Union law and, for national rules, German law (BGB, PAngV, UStG, AO).

Actors: customer (a consumer with an account), guest (a consumer who orders without an account), support agent,
warehouse staff, finance staff, the payment provider, the carrier. "The shop" is the product's system.

Conventions every document keeps:
- Money in euro with two decimals, VAT included, written like EUR 49.90.
- Periods in calendar days unless "working days" is written. A day ends at 24:00 Europe/Berlin.
- Order states: placed, paid, in preparation, dispatched, delivered, cancelled, closed.
- Payment states: authorised, captured, voided, failed, partially refunded, refunded.
- Delivery states: awaiting dispatch, handed to carrier, out for delivery, delivered, delivery failed, returned to sender.
- Return states: requested, label issued, in transit, received, inspected, accepted, rejected, refunded.

Values fixed for the whole bundle (law or shop policy; cite the source where you state one as a rule):
- Right of withdrawal: 14 days from the day the customer receives the last item of the order (Consumer Rights
  Directive 2011/83/EU, Articles 9 to 16; BGB §§ 312g, 355, 356). The shop's returns policy extends it to 30 days.
- After a withdrawal the shop refunds all payments, standard delivery cost included, within 14 days of the notice,
  by the same means of payment; it may withhold the refund until it has the goods back or proof that they were sent.
- Return postage for a withdrawal: the customer pays, except where the order value was EUR 100.00 or more
  (shop policy: then the shop pays). For faulty goods the shop always pays.
- Legal guarantee for faulty goods: 2 years from delivery; a fault that shows within 1 year is presumed to have
  been there at delivery (Directive (EU) 2019/771).
- Standard delivery costs EUR 4.90 and is free from an order value of EUR 50.00. Express costs EUR 12.90.
- A cart reserves stock for 30 minutes after checkout starts. An unpaid order is cancelled after 7 days.
- Card payments are authorised at checkout and captured at dispatch; an authorisation is kept for at most 7 days.
  Strong customer authentication applies to card payments (PSD2, Regulation (EU) 2018/389), with the exemption
  for low-value payments up to EUR 30.00 that the payment provider may apply.
- Card data never reaches the shop's own systems; the payment provider holds it (PCI DSS).
- A price reduction shows the lowest price of the 30 days before it (Directive 98/6/EC, Article 6a; PAngV § 11).
- Every order gets an invoice with the fields of UStG § 14; invoices are kept for 10 years (AO § 147), also after
  the customer's account is erased.
- An account without a login for 3 years is erased after a warning 30 days before. Personal data requests
  (access, erasure) are answered within one month (GDPR, Article 12).
- An order can be cancelled free of charge until it is dispatched.
- The order confirmation is sent by email without delay after the order is placed.

Document tree (15 documents):
- docs/project.md (project): the shop as a whole: purpose, actors as terms, product-wide rules and decisions.
- docs/ordering/ordering.md (domain): catalogue, prices, cart, checkout, orders and their states.
  - docs/ordering/catalogue-prices.md (feature): product pages, price display, reductions, stock display.
  - docs/ordering/checkout.md (feature): cart, guest checkout, address, delivery choice, placing the order.
  - docs/ordering/order-changes.md (feature): cancelling and changing an order before and after dispatch.
- docs/payments/payments.md (domain): payment methods, authorisation, capture, refunds, invoices.
  - docs/payments/card-payments.md (feature): card authorisation, authentication, capture, failures.
  - docs/payments/refunds.md (feature): full and partial refunds, their timing and means.
  - docs/payments/invoices.md (feature): invoice content, numbering, corrections, retention.
- docs/fulfilment/fulfilment.md (domain): stock, dispatch, delivery, returns.
  - docs/fulfilment/delivery.md (feature): dispatch, tracking, failed delivery, delivery times.
  - docs/fulfilment/returns.md (feature): withdrawal, return labels, inspection, faulty goods.
- docs/accounts/accounts.md (domain): customer accounts, consent, personal data.
  - docs/accounts/registration-login.md (feature): registration, login, password reset, guest orders.
  - docs/accounts/personal-data.md (feature): access, correction, erasure, retention, inactive accounts.

Shape by type (as in the format): a project document has a purpose, terms, rules, decisions, a use case and
Open issues; a domain document has a purpose, terms, rules (from law or policy, each with a source), decisions
(each with its alternatives) and Open issues; a feature document has a purpose, use cases, requirements and
Open issues. Requirements refer to the rules and decisions they carry out and to the requirements they depend on
or make an exception to, in whatever document those are.
