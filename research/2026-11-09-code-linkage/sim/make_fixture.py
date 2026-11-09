"""Build a multi-language fixture repository for edlink.py. Usage: python3 -I make_fixture.py <empty dir>"""
import subprocess
import sys
from pathlib import Path

RULE = "1b2c3d4e-0000-4000-8000-000000000001"
DEC = "1b2c3d4e-0000-4000-8000-000000000002"
Q1 = "1b2c3d4e-0000-4000-8000-000000000003"   # Refund due date
Q2 = "1b2c3d4e-0000-4000-8000-000000000004"   # Acknowledgement email
Q3 = "1b2c3d4e-0000-4000-8000-000000000005"   # Return label (no code yet)
GONE = "1b2c3d4e-0000-4000-8000-000000000006"
UNKNOWN = "9f8e7d6c-0000-4000-8000-00000000000f"

FILES = {
    "docs/index.md": "# Features\n\n* [Refund](refund.md) - Refund payment\n",
    "docs/log.md": f"# Bundle log\n\n## 2026-11-09\n* **Removal**: `{GONE}` was in refund.md; said refunds go by cheque; "
                   "removed because cheques were dropped; replaced by nothing.\n",
    "docs/refund.md": f"""---
type: Feature
title: Refund payment
description: Paying the customer back after a withdrawal.
---

# Rules

## Withdrawal period

- ID: {RULE}
- Statement: The consumer has 14 days to withdraw.
- Source: Art. 9(1)

# Decisions

## Day counting by delivery country

- ID: {DEC}
- Statement: Deadlines skip the public holidays of the delivery country.
- Rationale: The customer lives there.
- Alternatives: the shop's country; rejected because customers do not know it.

# Requirements

## Refund due date

- ID: {Q1}
- Statement: The product MUST send the refund within 14 days of the withdrawal.
- Rationale: Carries out [Withdrawal period](#{RULE}).

## Acknowledgement email

- ID: {Q2}
- Statement: The product MUST email an acknowledgement within 10 minutes of submission.
- Rationale: Carries out [Day counting by delivery country](#{DEC}).

## Return label

- ID: {Q3}
- Statement: The product MUST email a prepaid return label.
- Rationale: Shop policy.
""",
    "src/refund.py": f"""# ed:{Q1}
REFUND_DAYS = 14

# ed:{Q1}
# ed:{DEC}
def refund_due(withdrawn_on, country):
    return add_working_days(withdrawn_on, REFUND_DAYS, country)


# ed:{Q1}
class RefundPlanner:
    pass

LIMIT = 30  # ed:{Q1}
""",
    "src/ack.ts": f"""// ed:{Q2}
export function sendAck(order: Order): void {{
  mail(order.email, "received");
}}

/*
 * ed:{Q2}
 */
export type Ack = {{ sentAt: Date }};

export const view = () => (
  <div>
    {{/* ed:{Q2} */}}
    <AckBanner />
  </div>
);
""",
    "src/days.go": f"""package days

// ed:{DEC}
func SkipHolidays(country string) bool {{
	return true
}}

// ed:{DEC}
""",
    "src/lib.rs": f"""/// ed:{Q1}
#[derive(Debug)]
pub struct Refund {{ amount: u64 }}
""",
    "src/ack.rb": f"""# ed:{Q2}
def ack(order)
  mail(order)
end
""",
    "src/conf.lua": f"""-- ed:{Q2}
local ACK_MINUTES = 10
""",
    "db/schema.sql": f"""-- ed:{Q1}
CREATE TABLE refunds (id bigint primary key, due date not null);
""",
    "config/app.yaml": f"""# ed:{Q2}
ack_minutes: 10
""",
    "web/index.html": f"""<!-- ed:{Q2} -->
<section id="ack"></section>
""",
    "web/style.css": f"""/* ed:{Q2} */
.ack {{ color: green; }}
""",
    "scripts/run.sh": f"""# ed:{Q1}
run_refunds() {{ echo run; }}
""",
    "src/math.c": f"""/*
 * ed:{Q1}
 */
int refund_days(void) {{ return 14; }}
""",
    "src/legacy.hs": f"""-- ed:{Q1.upper()}
refundDays = 14
""",
    "src/x.lisp": f""";; ed:{Q1[:20]}
(defun refund-days () 14)
""",
    "src/rule.kt": f"""// ed:{RULE}
const val WITHDRAWAL_DAYS = 14
""",
    "src/Old.java": f"""// ed:{GONE}
// ed:{UNKNOWN}
class Cheque {{}}
""",
    "src/blank.py": f"""# ed:{Q2}

def unrelated():
    pass
""",
    "data/list.json": f"""[
  "ed:{Q2}",
  "other"
]
""",
    "notes.txt": "shared:deadbeef1234 and red:abcdef012345 are not markers.\n",
    "run.bat": f"REM ed:{Q1}\necho run\n",
    "tests/test_refund.py": f"""# ed:{Q1}
def test_refund_due_within_14_days():
    assert refund_due("2026-11-02", "DE") == "2026-11-20"
""",
}


def main():
    root = Path(sys.argv[1])
    root.mkdir(parents=True, exist_ok=False)
    for rel, text in FILES.items():
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    (root / "assets").mkdir()
    (root / "assets/blob.bin").write_bytes(b"\x00\x01ed:" + Q1.encode() + b"\x00")
    subprocess.run(["git", "init", "-q", str(root)], check=True)
    subprocess.run(["git", "-C", str(root), "add", "-A"], check=True)
    subprocess.run(["git", "-C", str(root), "-c", "user.name=fixture", "-c", "user.email=f@x", "commit", "-qm",
                    "fixture"], check=True)
    print("fixture at", root)


if __name__ == "__main__":
    main()
