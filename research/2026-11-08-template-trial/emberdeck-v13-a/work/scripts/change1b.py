"""CHANGE-1 follow-up: move r-same-means to the domain with the other Art. 13 rules (feature size); log it."""
import re
SRC = "../src/"
p = open(SRC + "refund/refund-payment.md", encoding="utf-8").read()
d = open(SRC + "refund/refund.md", encoding="utf-8").read()
m = re.search(r"## \{\{id:r-same-means\}\}.*?\n\n(?=## |# )", p, re.S); assert m
p = p.replace(m.group(0), "", 1)
n = re.search(r"## \{\{id:r-refund-limit\}\}.*?\n\n(?=## |# )", d, re.S); assert n
d = d.replace(n.group(0), n.group(0) + m.group(0), 1)
open(SRC + "refund/refund-payment.md", "w", encoding="utf-8").write(p)
open(SRC + "refund/refund.md", "w", encoding="utf-8").write(d)
l = open(SRC + "log.md", encoding="utf-8").read()
old = "The term \"first scan\" gave way to \"evidence of sending\".\n"
assert l.count(old) == 1
l = l.replace(old, old + "* **Update**: Moved `{{uuid:r-same-means}}` (Same means of payment) from the refund payment feature to the [withdrawal and refund](refund/refund.md) domain, beside the other reimbursement rules; its content is unchanged.\n")
open(SRC + "log.md", "w", encoding="utf-8").write(l)
print("moved")
