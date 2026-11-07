#!/usr/bin/env python3
"""Stand-in for the tool's move command: move docs (a file or a directory) inside a bundle with `git mv`
and rewrite every relative markdown link in the bundle (v7 rule 2) so it still reaches its target.

usage: mvdoc.py DOCS_DIR SRC DST        (SRC, DST relative to DOCS_DIR)

Prints one line per rewritten link and a summary: links rewritten, split by kind
(UUID reference / doc link) and by file (moved file, index.md, log.md, other).
Same-doc `#uuid` links never change. Prose that names the old structure is not touched.
"""
import os
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

LINK = re.compile(r"(?<!!)\[([^\]]+)\]\(([^)\s]+)\)")
UUID = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")


def norm(p):
    return os.path.normpath(p).replace(os.sep, "/")


def main():
    root = Path(sys.argv[1]).resolve()
    src, dst = sys.argv[2].strip("/"), sys.argv[3].strip("/")
    files = [p.relative_to(root).as_posix() for p in sorted(root.rglob("*.md"))]
    if (root / src).is_dir():
        moved = {f: dst + f[len(src):] for f in files if f.startswith(src + "/")}
    else:
        moved = {src: dst}
    new_of = lambda f: moved.get(f, f)
    counts, by_file = Counter(), Counter()
    texts = {}
    for f in files:
        text = (root / f).read_text()
        def fix(m):
            label, target = m.group(1), m.group(2)
            if target.startswith(("http://", "https://", "#", "mailto:")):
                return m.group(0)
            path, hashsign, frag = target.partition("#")
            if not path:
                return m.group(0)
            old_target = norm(os.path.join(os.path.dirname(f), path))
            new_target = new_of(old_target)
            new_path = os.path.relpath(new_target, os.path.dirname(new_of(f)) or ".").replace(os.sep, "/")
            if new_path == path:
                return m.group(0)
            kind = "uuid-ref" if UUID.match(label) else "doc-link"
            where = ("moved" if f in moved else "index.md" if f.endswith("index.md")
                     else "log.md" if f.endswith("log.md") else "other")
            counts[kind] += 1
            by_file[where] += 1
            print(f"{f}: [{label[:12]}] {target} -> {new_path}{hashsign}{frag}")
            return f"[{label}]({new_path}{hashsign}{frag})"
        texts[f] = LINK.sub(fix, text)
    for f, t in texts.items():
        (root / f).write_text(t)
    for old, new in moved.items():
        (root / new).parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "mv", str(root / old), str(root / new)], check=True, cwd=root)
    print(f"moved {len(moved)} files; links rewritten: {sum(counts.values())} "
          f"({dict(counts)}); by file: {dict(by_file)}")


if __name__ == "__main__":
    main()
