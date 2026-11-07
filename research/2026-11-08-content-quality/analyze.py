#!/usr/bin/env python3
"""Unblind and summarise M1 (statement ratings) from both raters.

Reads key/key.json, blind/ratings-claude.md and codex-ratings.md. Prints, per rater and pooled:
mean per criterion by origin (emberdeck = ours-cr + ours-cors, RFC 9110), share of statements with a perfect score,
exact agreement and quadratic-weighted Cohen's kappa between raters per criterion, and origin-guess accuracy (blinding).
"""
import json
import re
from pathlib import Path
from statistics import mean

HERE = Path(__file__).parent
CRIT = ["U", "S", "V", "C", "A", "N"]


def load(path):
    rows = {}
    for line in path.read_text().split("\n"):
        m = re.match(r"^\| (S\d{2}) \| (\d) \| (\d) \| (\d) \| (\d) \| (\d) \| (\d) \| (\w+) \|", line)
        if m:
            rows[m.group(1)] = {**{c: int(m.group(i + 2)) for i, c in enumerate(CRIT)}, "G": m.group(8)}
    assert len(rows) == 80, (path, len(rows))
    return rows


def kappa(a, b, k=3):
    """Quadratic-weighted Cohen's kappa for ordinal scores 0..k-1."""
    n = len(a)
    w = [[1 - ((i - j) ** 2) / ((k - 1) ** 2) for j in range(k)] for i in range(k)]
    obs = [[0] * k for _ in range(k)]
    for x, y in zip(a, b):
        obs[x][y] += 1
    pa = [sum(1 for x in a if x == i) / n for i in range(k)]
    pb = [sum(1 for y in b if y == i) / n for i in range(k)]
    po = sum(w[i][j] * obs[i][j] / n for i in range(k) for j in range(k))
    pe = sum(w[i][j] * pa[i] * pb[j] for i in range(k) for j in range(k))
    return float("nan") if pe == 1 else (po - pe) / (1 - pe)


def main():
    key = json.load(open(HERE / "key/key.json"))
    origin = {s: ("emberdeck" if v["pool"].startswith("ours") else "rfc9110") for s, v in key.items()}
    pool = {s: v["pool"] for s, v in key.items()}
    raters = {"claude": load(HERE / "blind/ratings-claude.md"), "codex": load(HERE / "codex-ratings.md")}

    print("## Mean score per criterion (0-2)\n")
    print("| Rater | Group | n | " + " | ".join(CRIT) + " | All | Perfect (all 2) |")
    print("|---|---|---|" + "---|" * (len(CRIT) + 2))
    groups = [("emberdeck", lambda s: origin[s] == "emberdeck"), ("  CR", lambda s: pool[s] == "ours-cr"),
              ("  CORS", lambda s: pool[s] == "ours-cors"), ("RFC 9110", lambda s: origin[s] == "rfc9110")]
    for rname in ["claude", "codex", "both"]:
        for gname, f in groups:
            ids = [s for s in key if f(s)]
            def score(s, c):
                if rname == "both":
                    return mean(raters[r][s][c] for r in ("claude", "codex"))
                return raters[rname][s][c]
            cm = [mean(score(s, c) for s in ids) for c in CRIT]
            perfect = sum(1 for s in ids if all(score(s, c) == 2 for c in CRIT)) / len(ids)
            print(f"| {rname} | {gname} | {len(ids)} | " + " | ".join(f"{x:.2f}" for x in cm)
                  + f" | {mean(cm):.2f} | {perfect:.0%} |")

    print("\n## Agreement between raters (80 statements)\n")
    print("| Criterion | Exact agreement | Weighted kappa |")
    print("|---|---|---|")
    for c in CRIT:
        a = [raters["claude"][s][c] for s in sorted(key)]
        b = [raters["codex"][s][c] for s in sorted(key)]
        agree = sum(1 for x, y in zip(a, b) if x == y) / 80
        print(f"| {c} | {agree:.0%} | {kappa(a, b):.2f} |")

    print("\n## Blinding: origin guesses\n")
    print("| Rater | Correct | Wrong | Unsure |")
    print("|---|---|---|---|")
    for r, rows in raters.items():
        truth = {s: ("project" if origin[s] == "emberdeck" else "standard") for s in key}
        correct = sum(1 for s in key if rows[s]["G"] == truth[s])
        unsure = sum(1 for s in key if rows[s]["G"] == "unsure")
        print(f"| {r} | {correct} | {80 - correct - unsure} | {unsure} |")

    print("\n## Statements both raters scored below 2 on a criterion, emberdeck only\n")
    for s in sorted(key):
        if origin[s] != "emberdeck":
            continue
        low = [c for c in CRIT if raters["claude"][s][c] < 2 and raters["codex"][s][c] < 2]
        if low:
            print(f"- {s} ({pool[s]}): {', '.join(low)}: {key[s]['text'][:110]}")


if __name__ == "__main__":
    main()
