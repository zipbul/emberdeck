"""CHANGE-1 (policy change of 2026-11-20): refund trigger after grading; customer pays return shipping below EUR 30.
Run once from work/scripts; every replacement asserts its old text occurs exactly once."""
import re

SRC = "../src/"


def load(p):
    return open(SRC + p, encoding="utf-8").read()


def save(p, t):
    open(SRC + p, "w", encoding="utf-8").write(t)


def rep(t, old, new):
    assert t.count(old) == 1, old[:80]
    return t.replace(old, new)


def block(t, slug, new):
    """Replace a whole item (heading to the next heading) by new text."""
    m = re.search(r"## \{\{id:%s\}\}.*?\n\n(?=## |# )" % re.escape(slug), t, re.S)
    assert m, slug
    return t.replace(m.group(0), new.strip("\n") + "\n\n", 1)


def after(t, slug, new):
    """Insert new item(s) after the item with this slug."""
    m = re.search(r"## \{\{id:%s\}\}.*?\n\n(?=## |# )" % re.escape(slug), t, re.S)
    assert m, slug
    return t.replace(m.group(0), m.group(0) + new.strip("\n") + "\n\n", 1)


# ---------------------------------------------------------------- refund/refund.md (domain)
t = load("refund/refund.md")
t = rep(t, "- **return parcel**: a parcel in which the customer sends withdrawn items back, carrying the shop's prepaid return label.\n",
        "- **return parcel**: a parcel in which the customer sends withdrawn items back, with the shop's prepaid return label or by another carrier.\n"
        "- **evidence of sending**: for a return parcel with the shop's label, the carrier's first scan of it; for one sent by another carrier, the proof of sending the customer supplies.\n")
t = after(t, "r-return-cost", """
## {{id:r-precontract-cost}}Information on return costs

- Statement: Before the customer is bound by a distance contract, the shop informs the customer, clearly and comprehensibly and where applicable, that the customer will have to bear the cost of returning the goods in case of withdrawal.
- Source: Art. 6(1)(i)[^crd]
""")
t = block(t, "d-return-shipping", """
## {{id:d-return-shipping}}Return shipping

- Statement: The shop does not collect goods. When the withdrawn items' prices total €30 or more, the shop pays return shipping and emails a prepaid return label. Below €30 the customer pays it: the shop offers its prepaid label for €4.95, deducted from the refund, or the customer sends the items by any carrier at their own cost. The pre-contract information says so.
- Rationale: {{ref:r-return-cost}} leaves the direct cost of returning goods with the customer unless the shop agrees to bear it or did not inform the customer ({{ref:r-precontract-cost}}). The shop bears it for withdrawals of €30 or more and leaves it with the customer below that; its own label at a fixed €4.95, taken off the refund, needs no separate payment. Because the shop does not offer to collect, {{ref:r-withholding}} lets it hold the refund until the goods are back or there is evidence of sending.
- Alternatives: The customer always pays return shipping: every customer would bear it, whatever the withdrawal's value. The shop always pays, the policy until 2026-11-20: every return, however small, would cost the shop postage. Collection by courier: the shop would arrange every pick-up and, having offered to collect, could not hold the refund until the goods are back.
- Consequences: Each withdrawal's label terms depend on its total. Orders placed without the information on return costs keep free return shipping. A customer who uses another carrier supplies their own evidence of sending.
""")
t = after(t, "q-working", """
## {{id:q-precontract}}Return costs in the pre-contract information

- Statement: Before the customer places an order, the product MUST state that on a withdrawal whose items' prices total less than €30 the customer pays return shipping: €4.95 deducted from the refund for the shop's prepaid label, or the cost of sending the items by any carrier.
- Rationale: Carries out {{ref:r-precontract-cost}} for {{ref:d-return-shipping}}. Without this statement the customer bears no return cost ({{ref:r-return-cost}}).

## {{id:q-proof}}Proof of sending by another carrier

- Statement: The product MUST let a customer who sends withdrawn items by a carrier other than the shop's label supply proof of sending, such as a tracking number or a postage receipt, and record the day it was supplied as the day of the evidence of sending.
- Rationale: Carries out {{ref:r-withholding}}: the shop's right to hold the refund ends when the customer supplies evidence of sending, which for a parcel with the shop's label is the carrier's first scan. Customers can use any carrier under {{ref:d-return-shipping}}. The ways of supplying it are added.
""")
t = rep(t, "Affects: {{ref:q-calendar}}, {{ref:q-working}}\n",
        "Affects: {{ref:q-calendar}}, {{ref:q-working}}\n"
        "- Nothing records that the €4.95 label charge does not exceed the direct cost of returning the goods, which is all the customer bears under {{ref:r-return-cost}}. Affects: {{ref:d-return-shipping}}, {{ref:q-precontract}}, {{ref:q-label-offer}}\n")
save("refund/refund.md", t)

# ---------------------------------------------------------------- refund/return-request.md
t = load("refund/return-request.md")
t = rep(t, """A customer who wants to undo a purchase, in full or in part, withdraws from it and sends the goods back. This feature
covers the withdrawal function on the shop's website, withdrawals made by other means, the acknowledgement and the
return label. The refund that follows is in [Refund payment](refund-payment.md).""",
        """A customer withdraws from an order, in full or in part, and sends the goods back. This feature covers the withdrawal
function, withdrawals by other means, the acknowledgement and return labels; the refund is in [Refund payment](refund-payment.md).""")
t = block(t, "q-label", """
## {{id:q-label}}Free return label

- Statement: For a withdrawal whose items' prices total €30 or more, or from an order whose pre-contract information did not state that the customer pays return shipping, the product MUST email the customer a free prepaid return label for the withdrawn items with the acknowledgement of an online withdrawal, or, for any other withdrawal, when an agent records it.
- Rationale: Carries out {{ref:d-return-shipping}}. An order placed without the statement of {{ref:q-precontract}} leaves the customer no return cost ({{ref:r-return-cost}}). Sending the label at once is added, so the customer can send the goods within {{ref:r-return-deadline}}.

## {{id:q-label-offer}}Paid return label below €30

- Statement: For a withdrawal whose items' prices total less than €30, from an order whose pre-contract information stated that the customer pays return shipping, the product MUST offer the shop's prepaid return label for €4.95, deducted from the refund, with the acknowledgement or when an agent records the withdrawal, and email the label only if the customer accepts.
- Rationale: Carries out {{ref:d-return-shipping}}, which {{ref:q-precontract}} announces. Making the offer with the acknowledgement is added, so the customer can choose before sending; no label is sent by default, as the customer pays for it.
""")
t = rep(t, "4. The product emails the acknowledgement ({{ref:q-ack}}) with a prepaid return label ({{ref:q-label}}).",
        "4. The product emails the acknowledgement ({{ref:q-ack}}) with a free prepaid return label ({{ref:q-label}}).")
t = rep(t, "a customer service agent records the withdrawal ({{ref:q-other-means}}) and the product emails the return label ({{ref:q-label}}); resume at 5.",
        "a customer service agent records the withdrawal ({{ref:q-other-means}}) and the product emails the free label or the offer of one ({{ref:q-label}}, {{ref:q-label-offer}}); resume at 5.")
t = rep(t, "- 4a. The acknowledgement cannot be delivered to the email address: (no requirement yet); the use case ends.",
        """- 4a. The withdrawn items' prices total less than €30: the acknowledgement offers the shop's label for €4.95 instead ({{ref:q-label-offer}}); the customer accepts it, or sends the items by another carrier and supplies proof of sending ({{ref:q-proof}}); resume at 5.
  - Example: From an order placed on 25 November 2026, whose pre-contract information stated the return cost, the customer withdraws one tea towel (€15.00), declines the label, posts the towel and supplies the postage receipt. Had they withdrawn only one tea towel from order H-1042, placed before that statement, the label would have been free ({{ref:q-label}}).
- 4b. The acknowledgement cannot be delivered to the email address: (no requirement yet); the use case ends.""")
t = rep(t, "- Nothing says how many labels the shop issues when withdrawn items need several parcels. Affects: {{ref:q-label}}, {{ref:q-due}}",
        "- Nothing says how many labels the shop issues when withdrawn items need several parcels, or whether the refund then waits for the grading of all of them. Affects: {{ref:q-label}}, {{ref:q-label-offer}}, {{ref:q-due}}")
save("refund/return-request.md", t)

# ---------------------------------------------------------------- refund/refund-payment.md
t = load("refund/refund-payment.md")
t = rep(t, """After a withdrawal the shop pays the customer back, less a deduction for items returned with diminished value. This
feature covers grading returned items, the refund's amount, date and means, and contesting a grade. Withdrawing is in
[Return request](return-request.md); what the shop reimburses, and by when, is in [Withdrawal and refund](refund.md).""",
        """After a withdrawal the shop grades the returned items and pays the customer back, less any deductions. Withdrawing is in
[Return request](return-request.md); what the shop reimburses, and by when, is in [Withdrawal and refund](refund.md).""")
t = rep(t, "- **first scan**: the carrier's first recorded scan of a return parcel.\n", "")
t = rep(t, "- Consequences: The refund amount depends on grading, which needs the goods at the warehouse; see the first open issue.",
        "- Consequences: The refund waits for grading, which needs the goods at the warehouse; when grading is not finished by the Directive's limit, no deduction is taken ({{ref:d-refund-trigger}}).")
t = block(t, "d-refund-trigger", """
## {{id:d-refund-trigger}}Refund trigger

- Statement: The refund is sent within 2 working days after warehouse staff finish grading every returned item, and never later than the Directive's limit. If grading is not finished by that limit, the shop refunds without any deduction and does not claim diminished value afterwards.
- Rationale: Waiting for grading lets every deduction come off the refund, as {{ref:d-diminished-value}} requires. {{ref:r-refund-limit}} and {{ref:r-withholding}}, which applies because the shop does not collect goods ({{ref:d-return-shipping}}), set the limit; refunding without deductions when grading runs late keeps the refund within it without the later claim that {{ref:d-diminished-value}} rejects.
- Alternatives: Keep the first-scan trigger and claim deductions separately after refunding: the refund would come sooner, but the shop would recover deductions after paying. The first-scan trigger with deductions taken off the refund, the policy until 2026-11-20: the refund fell due before the goods arrived, so items were not yet graded.
""")
t = rep(t, "- Statement: When an item is graded, the product MUST email",
        "- Statement: When an item is graded before its withdrawal's refund is sent, the product MUST email")
t = rep(t, "a customer can contest only a grade they know. The email is added as the way they learn it.",
        "a customer can contest only a grade they know. The email is added as the way they learn it. A grade made after a refund sent without deductions takes nothing off it ({{ref:d-refund-trigger}}), so it is not emailed.")
t = rep(t, """minus the deduction for each of those items graded "handled" or "used"; no part""",
        """minus the deduction for each of those items graded "handled" or "used", and minus €4.95 when the customer accepted the shop's paid return label; no part""")
t = rep(t, "- Rationale: Carries out {{ref:r-reimburse-all}}, {{ref:d-partial}}, {{ref:r-supplementary}} and {{ref:d-diminished-value}}.",
        "- Rationale: Carries out {{ref:r-reimburse-all}}, {{ref:d-partial}}, {{ref:r-supplementary}}, {{ref:d-diminished-value}} and {{ref:d-return-shipping}}, with the label charge accepted under {{ref:q-label-offer}}.")
t = rep(t, "- Statement: The product MUST send a withdrawal's refund within 2 working days after the earlier of the return parcel's first scan and its arrival at the warehouse, and no later than 14 days after the withdrawal date; before either event it sends none.",
        "- Statement: The product MUST send a withdrawal's refund within 2 working days after warehouse staff finish grading its returned items, and no later than 14 days after the withdrawal date once there is evidence of sending or the parcel has arrived; before either it sends none.")
t = rep(t, "- Rationale: Carries out {{ref:d-refund-trigger}}, {{ref:r-refund-limit}} and {{ref:r-withholding}}.",
        "- Rationale: Carries out {{ref:d-refund-trigger}}, {{ref:r-refund-limit}} and {{ref:r-withholding}}, with evidence of sending as recorded under {{ref:q-proof}} for other carriers.")
t = after(t, "q-due", """
## {{id:q-no-deduction}}Refund without deductions at the limit

- Statement: When a withdrawal's refund falls due at the 14-day limit before all its returned items are graded, the product MUST send it with no deduction for diminished value; grades made afterwards do not change it.
- Parents: {{ref:q-due}}, {{ref:q-amount}}
- Rationale: Carries out {{ref:d-refund-trigger}}.
""")
t = rep(t, """It is due by Thursday 12 November, the second working day after the scan because 11 November is a public holiday in France,[^ema] which is before the limit of Friday 13 November.
5. The payment provider credits the customer.""",
        """It is due by Friday 13 November: the second working day after grading, as 11 November is a public holiday in France,[^ema] and the last day of the 14-day limit.""")
m = re.search(r"- 1b\. The parcel is first scanned late:.*?\n- 2a\. The refund falls due before an item is graded: \(no requirement yet\); resume at 4\.\n", t, re.S)
assert m
t = t.replace(m.group(0), """- 2a. Grading is not finished by the 14-day limit: the product sends the refund without deductions ({{ref:q-no-deduction}}); the use case ends.
  - Example: First scan on Thursday 12 November and arrival on Monday 16 November. The limit after the withdrawal on 30 October ends on Friday 13 November, so €80.00 (€75.00 plus €5.00 of delivery) is sent by then, and the grades made on 16 November are not emailed.
""")
m = re.search(r"- The refund falls due 2 working days after the first scan .*?\n- When the first scan or arrival comes more than 14 days after the withdrawal date, the Directive's limit has passed and nothing says when the refund is due\. Affects: \{\{ref:d-refund-trigger\}\}, \{\{ref:q-due\}\}\n", t, re.S)
assert m
t = t.replace(m.group(0), """- When evidence of sending or arrival comes more than 14 days after the withdrawal date, the Directive's limit has passed and nothing says when the refund is due or whether it still waits for grading. Affects: {{ref:d-refund-trigger}}, {{ref:q-due}}, {{ref:q-no-deduction}}
- Nothing says whether a refund sent without deductions at the limit still takes off the €4.95 label charge. Affects: {{ref:q-no-deduction}}, {{ref:q-amount}}
""")
save("refund/refund-payment.md", t)

# ---------------------------------------------------------------- log.md (new entries above the existing ones)
t = load("log.md")
t = rep(t, "# Update Log\n\n", """# Update Log

## 2026-11-20
* **Update**: Applied the shop's policy change of 2026-11-20 on the refund trigger. `{{uuid:d-refund-trigger}}` (Refund trigger) now sends the refund within 2 working days after warehouse staff finish grading every returned item, never later than the Directive's limit, and without deductions or a later claim when grading misses that limit; it replaces the trigger of the carrier's first scan or arrival and resolves the open issue on refunds falling due before grading. Changed to match: `{{uuid:q-due}}` (Refund due date), `{{uuid:q-grade-email}}` (Grade email, now only for grades made before the refund is sent) and the Consequences of `{{uuid:d-diminished-value}}`. Added `{{uuid:q-no-deduction}}` (Refund without deductions at the limit).
* **Update**: Applied the shop's policy change of 2026-11-20 on return shipping. `{{uuid:d-return-shipping}}`, retitled from "Shop pays return shipping" to "Return shipping", now has the customer pay return shipping when the withdrawn items' prices total less than €30: the shop's label for €4.95, deducted from the refund, or any carrier at the customer's cost. `{{uuid:q-label}}`, retitled from "Return label" to "Free return label", now covers withdrawals of €30 or more and orders placed without the return-cost information; `{{uuid:q-amount}}` (Refund amount) deducts an accepted label charge. Added `{{uuid:r-precontract-cost}}` (Information on return costs), `{{uuid:q-precontract}}` (Return costs in the pre-contract information), `{{uuid:q-label-offer}}` (Paid return label below €30) and `{{uuid:q-proof}}` (Proof of sending by another carrier). The term "first scan" gave way to "evidence of sending".

""")
save("log.md", t)
print("change1 applied")
