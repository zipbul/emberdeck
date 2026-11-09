"""CHANGE-2 rule 15 review: corrections to flagged items that no longer held."""
SRC = "../src/"
def fix(p, pairs):
    t = open(SRC + p, encoding="utf-8").read()
    for a, b in pairs:
        assert t.count(a) == 1, a[:80]; t = t.replace(a, b)
    open(SRC + p, "w", encoding="utf-8").write(t)
fix("refund/refund-payment.md", [
 ("""- Statement: Warehouse staff MUST grade each item of a return parcel "as new", "handled" or "used" within 2 working days after the parcel's arrival at the warehouse.""",
  """- Statement: Warehouse staff MUST grade each returned item, whether it came in a return parcel or by courier collection, "as new", "handled" or "used" within 2 working days after its arrival at the warehouse."""),
])
fix("refund/return-request.md", [
 ("the product emails the free label or the offer of a paid one ({{ref:q-label}}, {{ref:q-paid-label-offer}}); resume at 5.",
  "the product emails the free label or the offer of a paid one ({{ref:q-label}}, {{ref:q-paid-label-offer}}), or books a courier for large furniture ({{ref:q-collect}}); resume at 5."),
])
fix("refund/refund.md", [
 ("features share: how every deadline is counted, who pays for returning goods and what the customer is told about it\nbefore buying,",
  "features share: how every deadline is counted, who pays for returning goods, which goods the shop collects, what the\ncustomer is told about return costs before buying,"),
])
fix("log.md", [
 ("* **Update**: Applied the shop's policy change of 2026-12-01 on contests:",
  "* **Update**: The review of flagged items (v14 rule 15) for the large-furniture change corrected `{{uuid:q-grading}}` (Grading within 2 working days), which covered only items in a return parcel and now covers collected items too, and the use case \"Withdraw from items of an order\", whose withdrawals by other means now also lead to a courier collection.\n* **Update**: Applied the shop's policy change of 2026-12-01 on contests:"),
])
print("ok")
