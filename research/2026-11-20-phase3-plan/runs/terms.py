import os, re, sys, statistics
sys.path.insert(0, os.path.dirname(__file__))
ID_LINE = re.compile(r'^- ID: ([0-9a-f-]{36})$'); ANCHOR = re.compile(r'^## <a name="([0-9a-f-]{36})"></a>')
REF = re.compile(r'\]\(([^)#\s]*)#([0-9a-f-]{36})\)'); TERM = re.compile(r'^- \*\*([^*]+)\*\*:')
def parse(bundle):
    items, term_refs = {}, set()
    for dp, _, fs in os.walk(bundle):
        for f in fs:
            if not f.endswith('.md') or f in ('index.md','log.md'): continue
            lines = open(os.path.join(dp,f), encoding='utf-8').read().split('\n')
            section, start = None, None
            def close(end):
                if start is None: return
                blk = lines[start:end]
                m = next((ID_LINE.match(l) or ANCHOR.search(l) for l in blk if ID_LINE.match(l) or ANCHOR.search(l)), None)
                if m: items[m.group(1)] = {'kind': section, 'refs': {r.group(2) for r in REF.finditer('\n'.join(blk))}}
            for i,l in enumerate(lines):
                if l.startswith('# '): close(i); start=None; section=l[2:].strip()
                elif l.startswith('## '): close(i); start=i
                elif section == 'Terms' and (TERM.match(l) or (l.startswith('  ') and term_open)):
                    term_refs |= {r.group(2) for r in REF.finditer(l)}
                term_open = section == 'Terms' and (TERM.match(l) is not None or (l.startswith('  ') and 'term_open' in dir()))
            close(len(lines))
    return items, term_refs
def reach(start, items):
    seen, todo = set(start), list(start)
    while todo:
        x = todo.pop()
        for r in items.get(x, {}).get('refs', ()):
            if r in items and r not in seen: seen.add(r); todo.append(r)
    return seen
for name, b in zip(sys.argv[1::2], sys.argv[2::2]):
    items, term_refs = parse(b)
    reqs = [i for i,v in items.items() if v['kind']=='Requirements']
    TR = reach({t for t in term_refs if t in items}, items)
    clos = {r: reach({r}, items) for r in reqs}
    per_edit = [len(reqs) if i in TR else sum(1 for r in reqs if i in clos[r]) for i in items]
    print(f"{name}: items {len(items)}, requirements {len(reqs)}, items reached from term definitions {len(TR)}; re-opened per item edit with item-level term context: mean {statistics.mean(per_edit):.2f} ({100*statistics.mean(per_edit)/len(reqs):.0f}%)")
