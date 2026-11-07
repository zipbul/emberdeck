#!/usr/bin/env python3
"""Convert the v4 sim bundle in sim5/docs to proposal v5, in place.

Mechanical steps (each counted in the printed report):
  1. bare UUID references -> UUID-labelled links to the owning doc (rule 3)
  2. `- Derived from:` -> `- Parents:` (rule 4); "Follows/Applies decision <uuid>" -> "Follows/Applies [<uuid>](...)"
  3. "Open question:" / "Known deviation:" tails of Rationale/Consequences -> `# Open questions` (rule 6)
  4. examples get an `## <intro>` heading and an `Illustrates:` line (mapping below is a human judgment)
  5. per-doc duplicate `sources` entries merged by resource URL (rule 5)
  6. repository sources (github.com/zipbul/zipbul/...) dropped with their cites and definitions (rule 5)
Not mechanical (left for manual follow-up and reported): un-prefixed open questions, one-obligation splits.
"""
import re
import sys
from pathlib import Path

import yaml

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).parent / "docs")
UUID = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
REPO_PREFIX = "https://github.com/zipbul/zipbul/"

# Human judgment: which requirements each example illustrates (keyed by the v4 intro line).
EXAMPLE_LINKS = {
    "Registration in a module (one value in both phases):": ["8527752e-c64f-490a-8bc8-152bdcc30b2e", "2bcc2f1e-53fb-428b-9dd3-360c7b7fbaa4", "105ba095-ed49-49bc-b5e2-508fd4f6378f"],
    "Read path, handler sets the validators:": ["73f4f8b1-a83e-46b3-9223-c40e571e8b2d", "821feb62-fd31-4b18-b6fb-d62f9ce34649", "284d1867-b810-4042-a4a0-67730b149215"],
    "Lost-update protection, the `PUT` handler does not run:": ["41129acb-6bde-472f-ae9e-1e4d363e7ccf", "5a815234-6728-4160-830e-7bddba0c82cc"],
    "Outcome table (current `ETag: \"1\"`, current Last-Modified `T`, `getValidators` configured):": [
        "41129acb-6bde-472f-ae9e-1e4d363e7ccf", "6bb99dd7-10e6-4ec9-b197-fab6a3553f9e", "80f04958-20e4-4b4c-bf7c-6f53c4acb2ce",
        "887dd3d5-3e8a-442e-8f40-f91e717f73f1", "821feb62-fd31-4b18-b6fb-d62f9ce34649", "5110f564-5224-462e-8750-d188527b7d96",
        "03d5fece-4229-4e9e-a0d9-03a714e42cbc", "54572ce1-a410-4b7f-bbc9-fae1abe50f18"],
    "Registration with a credentialed allowlist:": ["b1c32eb7-4cfa-4ad7-89ac-178980d05ad5", "15e98f2d-7254-4c4d-9078-d812873d41d8", "23c1889c-09bd-4077-af45-73b8d358c4a9", "c9e0c65a-5aca-4854-8541-3fef8f82cfd4"],
    "Accepted preflight for the configuration above:": [
        "fa1abd78-30b7-41ff-9b0a-00f2bbe69c5f", "9dcfde6a-275b-4203-8efb-3632b68e1123", "dd2de399-f562-4e38-b4dd-e2580a000185",
        "5865124b-01d7-4b6a-a8ca-501ea1ec4dab", "f95cf38e-f94c-4b56-977c-41aedfefb01f", "5a1e855c-8555-4116-a899-55bab2769c90",
        "c9e0c65a-5aca-4854-8541-3fef8f82cfd4", "57bdd9aa-0b83-4ff8-9c7c-e8b2b22e5aa7"],
    "Rejected actual request (the handler still runs; the browser hides the response):": ["a9bcc577-9f55-4923-8242-a65bd2984749", "284df32f-52b6-40db-9d1c-06675313820a", "57bdd9aa-0b83-4ff8-9c7c-e8b2b22e5aa7"],
    # Main subject is decision b8434fe6; the only requirement it shows is the origin-function failure.
    "Engine use in a custom adapter, with an explicit 403:": ["b8434fe6-e8c3-46cc-a49d-dec73a8434e0", "dd4949db-eaf1-4324-b3e0-11a65709f453"],
}

stats = {k: 0 for k in [
    "uuid_links", "derived_to_parents", "follows_rewritten", "applies_rewritten", "prose_links",
    "oq_prefixed", "kd_prefixed", "examples_linked", "example_links", "dup_sources_merged",
    "repo_sources_dropped", "repo_cites_dropped", "repo_defs_dropped", "claims_left_uncited"]}


def split_fm(text):
    m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    return m.group(1), text[m.end():]


def index_ids(docs):
    idx = {}
    for path, text in docs.items():
        section, title = None, None
        for line in text.splitlines():
            if line.startswith("# "):
                section = line[2:].strip()
            elif line.startswith("## "):
                title = line[3:].strip()
            m = re.match(rf"^- ID: ({UUID})$", line)
            if m:
                idx[m.group(1)] = ("/" + path, section, title)
    return idx


def rewrite_frontmatter(fm_text):
    """Drop repo sources, merge duplicate resources. Returns new text, kept ids, alias map."""
    data = yaml.safe_load(fm_text)
    srcs = data.get("sources", [])
    seen, alias, dropped = {}, {}, set()
    for s in srcs:
        if s["resource"].startswith(REPO_PREFIX):
            dropped.add(s["id"])
        elif s["resource"] in seen:
            alias[s["id"]] = seen[s["resource"]]
        else:
            seen[s["resource"]] = s["id"]
    stats["repo_sources_dropped"] += len(dropped)
    stats["dup_sources_merged"] += len(alias)
    # textual rewrite to keep formatting: each entry is "  - id:" + 2 lines
    out, lines, i = [], fm_text.splitlines(), 0
    while i < len(lines):
        m = re.match(r"^  - id: (\S+)$", lines[i])
        if m and (m.group(1) in dropped or m.group(1) in alias):
            i += 1
            while i < len(lines) and lines[i].startswith("    "):
                i += 1
            continue
        out.append(lines[i])
        i += 1
    if not any(re.match(r"^  - id:", l) for l in out):
        out = [l for l in out if l != "sources:"]
    return "\n".join(out), dropped, alias


def convert(path, text, idx):
    fm, body = split_fm(text)
    fm, dropped, alias = rewrite_frontmatter(fm)
    lines = body.split("\n")
    out, oqs, cur_id, section, in_fence = [], [], None, None, False

    def link(u):
        return f"[{u}]({idx[u][0]})"

    for line in lines:
        if line.startswith("```"):
            in_fence = not in_fence
        if in_fence or line.startswith("```"):
            out.append(line)
            continue
        if line.startswith("# "):
            section = line[2:].strip()
        m = re.match(rf"^- ID: ({UUID})$", line)
        if m:
            cur_id = m.group(1)
            out.append(line)
            continue
        # footnote definitions of dropped / aliased sources
        dm = re.match(r"^\[\^([^\]]+)\]:", line)
        if dm and (dm.group(1) in dropped or dm.group(1) in alias):
            stats["repo_defs_dropped"] += dm.group(1) in dropped
            continue
        # cites
        before = len(re.findall(r"\[\^[^\]]+\](?!:)", line))
        for d in dropped:
            n = len(re.findall(rf"\[\^{re.escape(d)}\](?!:)", line))
            stats["repo_cites_dropped"] += n
            line = re.sub(rf"\[\^{re.escape(d)}\](?!:)", "", line)
        for a, b in alias.items():
            line = re.sub(rf"\[\^{re.escape(a)}\](?!:)", f"[^{b}]", line)
        after = len(re.findall(r"\[\^[^\]]+\](?!:)", line))
        if before and not after:
            stats["claims_left_uncited"] += 1  # field line that had cites and now has none
        # Derived from -> Parents
        if line.startswith("- Derived from: "):
            ids = re.findall(UUID, line)
            line = "- Parents: " + ", ".join(link(u) for u in ids)
            stats["derived_to_parents"] += 1
            stats["uuid_links"] += len(ids)
        else:
            for kw, key in (("Follows decision ", "follows_rewritten"), ("Applies decision ", "applies_rewritten")):
                for u in re.findall(rf"{kw}({UUID})", line):
                    line = line.replace(f"{kw}{u}", f"{kw.split()[0]} {link(u)}")
                    stats[key] += 1
                    stats["uuid_links"] += 1
            def bare(m):
                stats["prose_links"] += 1
                stats["uuid_links"] += 1
                return link(m.group(0))
            line = re.sub(rf"(?<!\[){UUID}(?!\]\()", bare, line)
        # open questions / known deviations
        for marker, key in (("Open question: ", "oq_prefixed"), ("Known deviation: ", "kd_prefixed")):
            if marker in line and (line.startswith("- Rationale:") or line.startswith("- Consequences:")):
                head, tail = line.split(marker, 1)
                line = head.rstrip()
                oqs.append(f"- {link(cur_id)}: {tail[0].upper()}{tail[1:]}")
                stats[key] += 1
        # examples
        if section == "Examples" and line in EXAMPLE_LINKS:
            ids = EXAMPLE_LINKS[line]
            out.append(f"## {line.rstrip(':')}")
            out.append("")
            out.append("Illustrates: " + ", ".join(link(u) for u in ids) + ".")
            stats["examples_linked"] += 1
            stats["example_links"] += len(ids)
            stats["uuid_links"] += len(ids)
            continue
        out.append(line)

    body = "\n".join(out)
    # collapse blank-line runs left by removed definitions
    body = re.sub(r"\n{3,}", "\n\n", body)
    if oqs:
        # insert # Open questions before the footnote definition block (or at end)
        m = re.search(r"\n(\[\^[^\]]+\]: .*\n?)+$", body)
        block = "# Open questions\n\n" + "\n".join(oqs) + "\n"
        body = body[:m.start()] + "\n" + block + body[m.start():] if m else body.rstrip("\n") + "\n\n" + block
    return f"---\n{fm}\n---\n{body}"


def main():
    paths = sorted(p.relative_to(ROOT).as_posix() for p in ROOT.rglob("*.md") if p.name not in ("index.md", "log.md"))
    docs = {p: (ROOT / p).read_text() for p in paths}
    idx = index_ids(docs)
    for p, t in docs.items():
        (ROOT / p).write_text(convert(p, t, idx))
    for k, v in stats.items():
        print(f"{k}: {v}")
    missing = [k for k in EXAMPLE_LINKS if not any(k in t for t in docs.values())]
    print("example intros not found:", missing)


if __name__ == "__main__":
    main()
