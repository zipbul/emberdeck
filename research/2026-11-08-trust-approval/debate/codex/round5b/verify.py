import r5sim as r5
from pathlib import Path
r4, r2 = r5.r4, r5.r2
A, B = "docs/a/f1.md", "docs/b/f1.md"
files = r2.bundle16()
files[A] += "\n# Use cases\n\n## Do the thing\n\n- Actor: user\n\n1. The user runs [the other flow](../b/f1.md).\n"
root = r2.new(Path(__file__).parent, "fix-fixture", files)
before = r4.view(root)
assert before["valid"]
assert B not in before["out"][A]
r2.edit(root, B, "MUST do b11.", "MUST do something else entirely.")
after = r4.view(root)
assert after["valid"]
for fixed in (False, True):
    if fixed:
        # Controlled graph correction for the known, resolved inline link.
        before["out"][A].add(B)
        after["out"][A].add(B)
    for design in "cd":
        entries = {p: r4.bound(before, p, design) for p in before["docs"]}
        entries[B] = r4.bound(after, B, design)
        conf, ok = r5.evaluate(after, entries, design)
        assert (conf[A], ok[A]) == ((False, False) if fixed else (True, True))
        print(f"fixed={fixed} design={design} target_reconfirmed=True caller_confirmed={conf[A]} caller_buildable={ok[A]}")
print("PASS: valid fixtures; missing edge reproduced; adding resolved document edge closes gap.")
