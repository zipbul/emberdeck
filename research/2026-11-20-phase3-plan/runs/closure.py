import os, re, subprocess, sys, json, shutil, statistics
ID_LINE = re.compile(r'^- ID: ([0-9a-f-]{36})$')
ANCHOR = re.compile(r'^## <a name="([0-9a-f-]{36})"></a>')
REF = re.compile(r'\]\(([^)#\s]*)#([0-9a-f-]{36})\)')
BIN = sys.argv[1]

def items(bundle):
    out = {}
    for dp, _, fs in os.walk(bundle):
        if '.emberdeck' in dp: continue
        for f in fs:
            if not f.endswith('.md') or f in ('index.md', 'log.md'): continue
            p = os.path.join(dp, f); doc = os.path.relpath(p, bundle)
            lines = open(p, encoding='utf-8').read().split('\n')
            section, start = None, None
            def close(end):
                if start is None: return
                block = '\n'.join(lines[start:end])
                m = next((ID_LINE.match(l) or ANCHOR.search(l) for l in lines[start:end] if ID_LINE.match(l) or ANCHOR.search(l)), None)
                if m: out[m.group(1)] = {'doc': doc, 'kind': section, 'refs': {r.group(2) for r in REF.finditer(block)}}
            for i, l in enumerate(lines):
                if l.startswith('# '): close(i); start = None; section = l[2:].strip()
                elif l.startswith('## '): close(i); start = i
            close(len(lines))
    return out

def item_closure(i, its):
    seen, todo = set(), [i]
    while todo:
        x = todo.pop()
        for r in its.get(x, {}).get('refs', ()):
            if r in its and r not in seen and r != i:
                seen.add(r); todo.append(r)
    return seen

def tokens(root):
    out = subprocess.run([BIN, 'status'], cwd=root, capture_output=True, text=True).stdout
    return {json.loads(l)['path']: json.loads(l)['token'] for l in out.splitlines()}

for name, src in [(a, b) for a, b in zip(sys.argv[2::2], sys.argv[3::2])]:
    root = os.path.join(os.path.dirname(BIN), 'm-' + name)
    shutil.rmtree(root, ignore_errors=True); os.makedirs(root); shutil.copytree(src, os.path.join(root, 'docs'))
    its = items(os.path.join(root, 'docs'))
    reqs = [i for i, v in its.items() if v['kind'] == 'Requirements']
    clos = {r: item_closure(r, its) for r in reqs}
    base = tokens(root)
    docs = sorted({v['doc'] for v in its.values()})
    # doc-token: edit each document once -> requirements whose own document token changed
    doc_hits = {}
    for d in docs:
        p = os.path.join(root, 'docs', d); orig = open(p).read(); open(p, 'a').write('\nx\n')
        now = tokens(root); open(p, 'w').write(orig)
        changed = {k for k in base if now.get(k) != base[k]}
        doc_hits[d] = sum(1 for r in reqs if 'docs/' + its[r]['doc'] in changed)
    # per item edit: average suspects
    item_edit_doc = [doc_hits[its[i]['doc']] for i in its]
    item_edit_item = [sum(1 for r in reqs if i == r or i in clos[r]) for i in its]
    print(f"{name}: items {len(its)}, requirements {len(reqs)}, documents {len(docs)}")
    print(f"  requirement item-closure size: mean {statistics.mean(len(c) for c in clos.values()):.1f}, max {max(len(c) for c in clos.values())}")
    print(f"  suspects per single-item edit: document token mean {statistics.mean(item_edit_doc):.1f} (of {len(reqs)}); item closure mean {statistics.mean(item_edit_item):.2f}, max {max(item_edit_item)}")
