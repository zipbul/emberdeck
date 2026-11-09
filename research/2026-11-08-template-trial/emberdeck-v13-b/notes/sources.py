"""Regenerate each src doc's `sources` frontmatter and footnote definitions from the footnotes its body cites."""
import pathlib, re
C = "https://eur-lex.europa.eu/eli/dir/2011/83/2026-09-27/eng#art_"
O = "https://eur-lex.europa.eu/eli/dir/2011/83/oj/eng#rct_"
CAT = {  # id: (title, resource), in output order
    "bcp14": ("BCP 14 (RFC 2119, RFC 8174)", "https://www.rfc-editor.org/info/bcp14"),
    **{f"crd-{a}": (f"Directive 2011/83/EU (consolidated 27.09.2026), Article {a}", C + a) for a in ["6", "9", "11", "11a", "13", "14"]},
    **{f"crd-r{r}": (f"Directive 2011/83/EU, recital {r}", O + r) for r in ["23", "37", "41", "44", "47"]},
    "d2673-r37": ("Directive (EU) 2023/2673, recital 37", "https://eur-lex.europa.eu/eli/dir/2023/2673/oj/eng#rct_37"),
    "reg-1182": ("Regulation (EEC, Euratom) No 1182/71 on periods, dates and time limits",
                 "https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:31971R1182"),
}
src = pathlib.Path(__file__).resolve().parent / "src"
for p in src.rglob("*.md"):
    if p.name in ("index.md", "log.md"):
        continue
    t = p.read_text()
    m = re.match(r"^---\n(.*?)\n---\n", t, re.S)
    fm, body = m.group(1), t[m.end():]
    body = re.sub(r"(?m)^\[\^[^\]]+\]: .*\n?", "", body).rstrip("\n") + "\n"
    cited = set(re.findall(r"\[\^([^\]]+)\]", body))
    unknown = cited - set(CAT)
    assert not unknown, (p.name, unknown)
    ids = [k for k in CAT if k in cited]
    fm = re.sub(r"(?ms)^sources:\n(?:  - .*\n?)*", "", fm).rstrip("\n")
    if ids:
        fm += "\nsources:\n" + "\n".join(
            f'  - {{ id: {k}, title: "{CAT[k][0]}", resource: "{CAT[k][1]}" }}' for k in ids)
        body += "\n" + "\n".join(f"[^{k}]: {CAT[k][0]} {CAT[k][1]}" for k in ids) + "\n"
    p.write_text(f"---\n{fm}\n---\n{body}")
print("sources regenerated")
