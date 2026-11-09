"""CHANGE-2 (policy change of 2026-12-01): courier collection of furniture over EUR 200; acknowledgement within
5 minutes; contest within 30 days of being told the grade. Every replacement asserts its old text occurs once."""
import re

SRC = "../src/"


def load(p):
    return open(SRC + p, encoding="utf-8").read()


def save(p, t):
    open(SRC + p, "w", encoding="utf-8").write(t)


def rep(t, old, new):
    assert t.count(old) == 1, old[:90]
    return t.replace(old, new)


def after(t, slug, new):
    m = re.search(r"## \{\{id:%s\}\}.*?\n\n(?=## |# )" % re.escape(slug), t, re.S)
    assert m, slug
    return t.replace(m.group(0), m.group(0) + new.strip("\n") + "\n\n", 1)


# ------------------------------------------------------------------ domain
t = load("refund/refund.md")
t = rep(t, "- Statement: The shop does not collect goods. When the withdrawn items' prices total €30 or more,",
        "- Statement: Except for large furniture ({{ref:d-collection}}), the shop does not collect goods. When the withdrawn items' prices total €30 or more,")
t = rep(t, "Because the shop does not offer to collect, {{ref:r-withholding}} lets it hold the refund until the goods are back or there is evidence of sending.",
        "For goods it does not offer to collect, {{ref:r-withholding}} lets it hold the refund until the goods are back or there is evidence of sending.")
t = after(t, "d-return-shipping", """
## {{id:d-collection}}Collection of large furniture

- Statement: For a withdrawn furniture item priced over €200, the shop collects the item by courier at no cost to the customer, instead of sending a return label.
- Rationale: Carriers refuse parcels over 30 kg, so a label does not bring large furniture back. Collecting at its own cost means the shop bears the return ({{ref:r-return-cost}}) and the customer has nothing to send ({{ref:r-return-deadline}}).
- Alternatives: A free prepaid label for large furniture too: carriers refuse items over 30 kg.
- Consequences: Having offered to collect, the shop cannot hold the refund until the item is back ({{ref:r-withholding}}), so a late collection can mean a refund without deductions ({{ref:d-refund-trigger}}). The criterion is price, not weight.
""")
t = after(t, "q-proof", """
## {{id:q-collect}}Courier collection

- Statement: When a withdrawal that includes a furniture item priced over €200 is recorded, the product MUST book a courier to collect each such item at no cost to the customer.
- Rationale: Carries out {{ref:d-collection}}.
""")
t = rep(t, "Affects: {{ref:d-return-shipping}}, {{ref:q-precontract}}, {{ref:q-paid-label-offer}}\n",
        "Affects: {{ref:d-return-shipping}}, {{ref:q-precontract}}, {{ref:q-paid-label-offer}}\n"
        "- Nothing says when the courier collects, how the date is agreed with the customer, or what happens when a collection fails. Affects: {{ref:q-collect}}\n"
        "- A furniture item of €200 or less that weighs over 30 kg still gets a label, which carriers refuse. Affects: {{ref:d-collection}}, {{ref:q-label}}\n"
        "- For a withdrawal that mixes a collected item with others, nothing says whether the collected item counts toward the €30 total, or whether the shop can hold the refund for the other items until they are back; the requirements count every withdrawn item and never hold such a refund. Affects: {{ref:q-label}}, {{ref:q-due}}, {{ref:q-due-collected}}\n")
save("refund/refund.md", t)

# ------------------------------------------------------------------ return request
t = load("refund/return-request.md")
t = rep(t, "## {{id:q-ack}}Acknowledgement within 10 minutes", "## {{id:q-ack}}Acknowledgement within 5 minutes")
t = rep(t, """- Statement: Within 10 minutes of the customer activating "Confirm withdrawal", the product MUST email to the statement's email address an acknowledgement giving the statement's content, the date and time of submission, and the last day for sending the goods back.""",
        """- Statement: Within 5 minutes of the customer activating "Confirm withdrawal", the product MUST email to the statement's email address an acknowledgement giving the statement's content, the date and time of submission, and the last day for sending the goods back, except that for an item collected under {{ref:q-collect}} it says that the item will be collected.""")
t = rep(t, """The shop sets 10 minutes as its limit for "without undue delay", so the obligation can be checked. The last day for sending the goods back is added from {{ref:r-return-deadline}}, counted from the withdrawal date under {{ref:q-calendar}}.""",
        """The shop sets 5 minutes as its limit for "without undue delay", so the obligation can be checked. The last day for sending the goods back is added from {{ref:r-return-deadline}}, counted from the withdrawal date under {{ref:q-calendar}}; a collected item has no such day, because that rule binds the customer only when the shop has not offered to collect.""")
t = rep(t, "the product MUST email the customer a free prepaid return label for the withdrawn items with the acknowledgement",
        "the product MUST email the customer a free prepaid return label for the withdrawn items other than those collected under {{ref:q-collect}}, and none when all are collected, with the acknowledgement")
t = rep(t, "The acknowledgement leaves by 18:50 and gives Friday 13 November",
        "The acknowledgement leaves by 18:45 and gives Friday 13 November")
t = rep(t, "- 4b. The acknowledgement cannot be delivered to the email address: (no requirement yet); the use case ends.",
        "- 4b. The acknowledgement cannot be delivered to the email address: (no requirement yet); the use case ends.\n"
        "- 4c. A withdrawn item is furniture priced over €200: the acknowledgement says it will be collected ({{ref:q-ack}}), the product books a courier for it ({{ref:q-collect}}) and sends no label for it ({{ref:q-label}}); resume at 5, where the courier collects the item.")
save("refund/return-request.md", t)

# ------------------------------------------------------------------ refund payment
t = load("refund/refund-payment.md")
t = rep(t, "{{ref:r-refund-limit}} and {{ref:r-withholding}}, which applies because the shop does not collect goods ({{ref:d-return-shipping}}), set the limit;",
        "{{ref:r-refund-limit}} and, for goods the shop does not collect ({{ref:d-return-shipping}}, {{ref:d-collection}}), {{ref:r-withholding}} set the limit;")
t = rep(t, "- Statement: The product MUST send a withdrawal's refund within 2 working days after warehouse staff finish grading",
        "- Statement: Except for a withdrawal covered by {{ref:q-due-collected}}, the product MUST send a withdrawal's refund within 2 working days after warehouse staff finish grading")
t = after(t, "q-due", """
## {{id:q-due-collected}}Refund due date with collection

- Statement: For a withdrawal that includes an item collected under {{ref:q-collect}}, the product MUST send the refund within 2 working days after warehouse staff finish grading its returned items and no later than 14 days after the withdrawal date, whether or not the goods are back.
- Parents: {{ref:q-working}}, {{ref:q-calendar}}
- Rationale: Carries out {{ref:d-refund-trigger}} and {{ref:r-refund-limit}} with the 2 working days of {{ref:q-due}}: having offered to collect, the shop cannot hold the refund until the goods are back ({{ref:r-withholding}}, {{ref:d-collection}}). Applying the limit to the whole withdrawal is added, as it meets the limit whatever the answer to the open issue on mixed withdrawals.
""")
t = rep(t, "It is the exception that {{ref:q-amount}} excludes, at the limit of {{ref:q-due}}.",
        "It is the exception that {{ref:q-amount}} excludes, at the limit of {{ref:q-due}} or {{ref:q-due-collected}}.")
t = rep(t, "- Statement: The product MUST accept a customer's contest of an item's grade until 14 days after the grade email was sent;",
        "- Statement: The product MUST accept a customer's contest of an item's grade until 30 days after the grade email was sent;")
t = rep(t, "A grade lowers the refund, so the customer can dispute it. The 14 days are the shop's own value, which fixes when a grade stands; counting from {{ref:q-grade-email}} is added, because a customer cannot contest a grade before learning it.",
        "A grade lowers the refund, so the customer can dispute it. The 30 days are the shop's own value, which fixes when a grade stands; the shop counts them from when the customer is told the grade, which is {{ref:q-grade-email}}.")
t = rep(t, "so the period for contesting ends on Tuesday 24 November.", "so the period for contesting ends on Thursday 10 December.")
t = rep(t, "- 1a. The 14 days have passed: the product refuses the contest", "- 1a. The 30 days have passed: the product refuses the contest")
t = rep(t, "- 1a. The customer never sends the parcel: the product sends no refund ({{ref:q-due}}); the use case ends.",
        "- 1a. The customer never sends the parcel: the product sends no refund ({{ref:q-due}}); the use case ends.\n"
        "- 1b. A withdrawn item is collected by courier ({{ref:q-collect}}): the refund falls due no later than 14 days after the withdrawal date, whether or not the item is back ({{ref:q-due-collected}}); resume at 2.\n"
        "  - Example: An armchair at €340.00 is withdrawn on Monday 7 December 2026, so the limit ends on Monday 21 December. The courier collects it on Thursday 10 December and it is graded \"as new\" on Friday 11 December, so the refund is due by Tuesday 15 December. Had the courier come only on Tuesday 22 December, the refund would be due by 21 December without deductions ({{ref:q-no-deduction}}).")
save("refund/refund-payment.md", t)

# ------------------------------------------------------------------ log (new entries above the 2026-12-01 conformance entries)
t = load("log.md")
U = lambda s: "`{{uuid:%s}}`" % s
t = rep(t, "## 2026-12-01\n", f"""## 2026-12-01
* **Update**: Applied the shop's policy change of 2026-12-01 on large furniture. Added {U('d-collection')} (Collection of large furniture): a withdrawn furniture item priced over €200 is collected by courier at no cost instead of being sent with a label. Added {U('q-collect')} (Courier collection) and {U('q-due-collected')} (Refund due date with collection), since the shop cannot hold the refund for goods it offered to collect. Changed to match: {U('d-return-shipping')} (Return shipping) now excepts large furniture; {U('q-label')} (Free return label) sends no label for collected items; {U('q-ack')} (Acknowledgement within 5 minutes) says a collected item will be collected instead of giving a sending deadline; {U('q-due')} (Refund due date) now excludes the case of {U('q-due-collected')}; the Rationales of {U('d-refund-trigger')} (Refund trigger) and {U('q-no-deduction')} (Refund without deductions at the limit).
* **Update**: Applied the shop's policy change of 2026-12-01 on the acknowledgement: {U('q-ack')}, retitled from "Acknowledgement within 10 minutes" to "Acknowledgement within 5 minutes", now obliges the email within 5 minutes of submission.
* **Update**: Applied the shop's policy change of 2026-12-01 on contests: {U('q-contest')} (Contest period) now accepts a contest until 30 days after the grade email, the way the customer is told the grade.
""")
save("log.md", t)
print("change2 applied")
